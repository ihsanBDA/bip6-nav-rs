use std::path::{Path, PathBuf};

use rusqlite::{Connection, OptionalExtension, params};

use crate::protocol::{MbtilesStats, SavedPlace};

/// SQLite MBTiles 1.3 store + `saved_places` table for Amazfit Bip 6 offline cache.
pub struct MbTilesStore {
    path: PathBuf,
    conn: Connection,
}

impl MbTilesStore {
    pub fn open_or_init(path: impl AsRef<Path>) -> Result<Self, String> {
        let path_buf = path.as_ref().to_path_buf();
        if let Some(parent) = path_buf.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("failed to create MBTiles directory: {e}"))?;
        }

        let conn = Connection::open(&path_buf).map_err(|e| {
            format!(
                "failed to open MBTiles database {}: {e}",
                path_buf.display()
            )
        })?;

        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;
             CREATE TABLE IF NOT EXISTS metadata (
                 name TEXT PRIMARY KEY,
                 value TEXT
             );
             CREATE TABLE IF NOT EXISTS tiles (
                 zoom_level INTEGER NOT NULL,
                 tile_column INTEGER NOT NULL,
                 tile_row INTEGER NOT NULL,
                 tile_data BLOB NOT NULL,
                 PRIMARY KEY (zoom_level, tile_column, tile_row)
             );
             CREATE TABLE IF NOT EXISTS saved_places (
                 id TEXT PRIMARY KEY,
                 kind TEXT NOT NULL,
                 name TEXT NOT NULL,
                 lat REAL NOT NULL,
                 lon REAL NOT NULL
             );
             INSERT OR IGNORE INTO metadata (name, value) VALUES ('name', 'bip6-nav-offline');
             INSERT OR IGNORE INTO metadata (name, value) VALUES ('format', 'png');
             INSERT OR IGNORE INTO metadata (name, value) VALUES ('type', 'baselayer');
             INSERT OR IGNORE INTO metadata (name, value) VALUES ('version', '1.3');",
        )
        .map_err(|e| format!("failed to initialize MBTiles schema: {e}"))?;

        Ok(Self {
            path: path_buf,
            conn,
        })
    }

    /// Open an existing MBTiles database read-only check.
    pub fn open_existing(path: impl AsRef<Path>) -> Result<Self, String> {
        let path_buf = path.as_ref().to_path_buf();
        if !path_buf.exists() {
            return Err(format!("MBTiles file not found: {}", path_buf.display()));
        }
        Self::open_or_init(path_buf)
    }

    /// Flip XYZ Y coordinate into MBTiles TMS Y coordinate.
    fn xyz_to_tms_y(z: u8, y: u32) -> u32 {
        let max_y = (1u32 << z).saturating_sub(1);
        max_y.saturating_sub(y)
    }

    pub fn get_tile(&self, z: u8, x: u32, y: u32) -> Result<Option<Vec<u8>>, String> {
        let tms_y = Self::xyz_to_tms_y(z, y);
        self.conn
            .query_row(
                "SELECT tile_data FROM tiles WHERE zoom_level = ?1 AND tile_column = ?2 AND tile_row = ?3",
                params![i64::from(z), i64::from(x), i64::from(tms_y)],
                |row| row.get::<_, Vec<u8>>(0),
            )
            .optional()
            .map_err(|e| format!("MBTiles query error: {e}"))
    }

    pub fn put_tile(&self, z: u8, x: u32, y: u32, data: &[u8]) -> Result<(), String> {
        let tms_y = Self::xyz_to_tms_y(z, y);
        self.conn
            .execute(
                "INSERT OR REPLACE INTO tiles (zoom_level, tile_column, tile_row, tile_data) VALUES (?1, ?2, ?3, ?4)",
                params![i64::from(z), i64::from(x), i64::from(tms_y), data],
            )
            .map_err(|e| format!("MBTiles insert error: {e}"))?;
        Ok(())
    }

    pub fn stats(&self) -> Result<MbtilesStats, String> {
        let (count, min_z, max_z): (i64, Option<i64>, Option<i64>) = self
            .conn
            .query_row(
                "SELECT COUNT(*), MIN(zoom_level), MAX(zoom_level) FROM tiles",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .map_err(|e| format!("MBTiles stats error: {e}"))?;

        let file_bytes = std::fs::metadata(&self.path).map(|m| m.len()).unwrap_or(0);
        Ok(MbtilesStats {
            path: self.path.display().to_string(),
            tile_count: count.max(0) as u64,
            min_zoom: min_z.map(|v| v.clamp(0, 24) as u8),
            max_zoom: max_z.map(|v| v.clamp(0, 24) as u8),
            file_bytes,
        })
    }

    pub fn list_places(&self) -> Result<Vec<SavedPlace>, String> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, kind, name, lat, lon FROM saved_places ORDER BY kind, name")
            .map_err(|e| format!("saved_places query error: {e}"))?;
        let rows = stmt
            .query_map([], |r| {
                Ok(SavedPlace {
                    id: r.get(0)?,
                    kind: r.get(1)?,
                    name: r.get(2)?,
                    lat: r.get(3)?,
                    lon: r.get(4)?,
                })
            })
            .map_err(|e| format!("saved_places map error: {e}"))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(|e| format!("saved_places row error: {e}"))?);
        }
        Ok(out)
    }

    pub fn upsert_place(&self, place: &SavedPlace) -> Result<(), String> {
        self.conn
            .execute(
                "INSERT OR REPLACE INTO saved_places (id, kind, name, lat, lon) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![place.id, place.kind, place.name, place.lat, place.lon],
            )
            .map_err(|e| format!("saved_places upsert error: {e}"))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mbtiles_roundtrip_and_stats() {
        let tmp = std::env::temp_dir().join(format!("bip6_test_{}.mbtiles", std::process::id()));
        let _ = std::fs::remove_file(&tmp);

        let store = MbTilesStore::open_or_init(&tmp).expect("init mbtiles");
        let sample = vec![0x89, 0x50, 0x4E, 0x47, 1, 2, 3, 4];
        store.put_tile(16, 52216, 33899, &sample).expect("put tile");

        let got = store.get_tile(16, 52216, 33899).expect("get tile");
        assert_eq!(got, Some(sample));

        let stats = store.stats().expect("stats");
        assert_eq!(stats.tile_count, 1);
        assert_eq!(stats.min_zoom, Some(16));
        assert_eq!(stats.max_zoom, Some(16));

        let place = SavedPlace {
            id: "home".to_string(),
            kind: "home".to_string(),
            name: "Rumah Jakarta".to_string(),
            lat: -6.2088,
            lon: 106.8456,
        };
        store.upsert_place(&place).expect("upsert place");
        let places = store.list_places().expect("list places");
        assert_eq!(places.len(), 1);
        assert_eq!(places[0].name, "Rumah Jakarta");

        let _ = std::fs::remove_file(&tmp);
    }
}
