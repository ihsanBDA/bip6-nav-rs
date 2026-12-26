use crate::protocol::{Bip6LayoutMode, GeoPoint, GmapsNotificationInput, RenderTheme};
use crate::renderer::render_map_png;
use crate::router::parse_gmaps_notification;

/// High-level Rust façade consumed by Android JNI / UniFFI thin shell (`RustCoreBridge.kt`).
#[derive(Debug, Clone)]
pub struct Bip6EngineHandle {
    pub zoom: u8,
    pub theme: RenderTheme,
    pub layout: Bip6LayoutMode,
}

impl Default for Bip6EngineHandle {
    fn default() -> Self {
        Self {
            zoom: 16,
            theme: RenderTheme::Amoled,
            layout: Bip6LayoutMode::Solid,
        }
    }
}

impl Bip6EngineHandle {
    pub fn parse_gmaps_json(&self, title: &str, text: &str, app: &str) -> Result<String, String> {
        let payload = parse_gmaps_notification(&GmapsNotificationInput {
            title: title.to_string(),
            text: text.to_string(),
            subtext: String::new(),
            app: app.to_string(),
            distance_to_turn_m: None,
            total_remaining_m: None,
            segment_name: None,
        });
        serde_json::to_string(&payload).map_err(|e| format!("serialize error: {e}"))
    }

    pub fn render_offline_frame(
        &self,
        lat: f64,
        lon: f64,
        heading_deg: f64,
    ) -> Result<Vec<u8>, String> {
        let out = render_map_png(
            GeoPoint { lat, lon },
            heading_deg,
            &[],
            &[],
            self.zoom,
            self.theme,
            self.layout,
            None,
            true,
        )?;
        Ok(out.png_bytes)
    }
}
