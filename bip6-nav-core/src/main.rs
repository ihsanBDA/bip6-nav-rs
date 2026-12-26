#![forbid(unsafe_code)]

use std::net::SocketAddr;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};

use bip6_nav_core::protocol::{
    Bip6LayoutMode, GeoPoint, GmapsNotificationInput, NavPayload, RenderTheme, VehicleMode,
    export_typescript_definitions,
};
use bip6_nav_core::renderer::{fetch_tile_online, render_map_png};
use bip6_nav_core::router::{
    build_route_pack, compute_route, derive_steps_from_polyline, parse_gmaps_notification,
    parse_gpx,
};
use bip6_nav_core::server::run_server;
use bip6_nav_core::spatial::{
    NavFsm, RouteIndex, bearing_deg, lat_lon_to_tile, validate_coords, validate_zoom,
};
use bip6_nav_core::storage::MbTilesStore;

#[derive(Debug, Parser)]
#[command(
    name = "bip6-nav-core",
    version,
    about = "Rust navigation core, AMOLED 8-bit PNG renderer, MBTiles store, and local server for Amazfit Bip 6"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Start local Axum HTTP server (127.0.0.1:8765) + Astryx Web Control UI (/ui).
    Serve {
        #[arg(long, default_value = "127.0.0.1:8765")]
        bind: String,
        #[arg(long)]
        mbtiles: Option<PathBuf>,
        #[arg(long)]
        ui_dir: Option<PathBuf>,
    },
    /// Render a single Bip 6 map frame as a compact 8-bit indexed palette PNG.
    Render {
        #[arg(long, allow_hyphen_values = true)]
        lat: f64,
        #[arg(long, allow_hyphen_values = true)]
        lon: f64,
        #[arg(long, default_value_t = 0.0, allow_hyphen_values = true)]
        heading: f64,
        #[arg(long, default_value_t = 16)]
        zoom: u8,
        #[arg(long)]
        gpx: Option<PathBuf>,
        #[arg(long, default_value = "amoled")]
        theme: String,
        #[arg(long, default_value = "solid")]
        layout: String,
        #[arg(long)]
        mbtiles: Option<PathBuf>,
        #[arg(long)]
        offline_only: bool,
        #[arg(long)]
        out: PathBuf,
    },
    /// Compute a route via Valhalla (fallback OSRM).
    Route {
        #[arg(long, allow_hyphen_values = true)]
        from: String,
        #[arg(long, allow_hyphen_values = true)]
        to: String,
        #[arg(long, default_value = "motorcycle")]
        mode: String,
        #[arg(long, default_value = "json")]
        format: String,
    },
    /// Compress a GPX track into a <= 8KB RoutePack JSON for Bip 6 Phone-Free Failover.
    RoutePack {
        #[arg(long)]
        gpx: PathBuf,
        #[arg(long, default_value_t = 8192)]
        max_bytes: usize,
        #[arg(long, default_value = "motorcycle")]
        mode: String,
        #[arg(long)]
        out: PathBuf,
    },
    /// Manage SQLite MBTiles 1.3 offline tile stores.
    Mbtiles {
        #[command(subcommand)]
        action: MbtilesCmd,
    },
    /// Replay a GPX track through R-Tree snapping and Kalman heading smoothing.
    GpxReplay {
        #[arg(long)]
        file: PathBuf,
        #[arg(long, default_value_t = 36.0)]
        speed: f64,
        #[arg(long, default_value = "motorcycle")]
        mode: String,
    },
    /// Parse a Google Maps / Waze Android notification into Bip 6 NavPayload JSON.
    ParseGmaps {
        #[arg(long)]
        title: String,
        #[arg(long)]
        text: String,
        #[arg(long, default_value = "com.google.android.apps.maps")]
        app: String,
    },
    /// Export shared Rust protocol types to TypeScript (`protocol.d.ts`).
    ExportTs {
        #[arg(long)]
        out: PathBuf,
    },
}

#[derive(Debug, Subcommand)]
enum MbtilesCmd {
    Init {
        #[arg(long)]
        out: PathBuf,
    },
    Stats {
        #[arg(long)]
        path: PathBuf,
    },
    Bake {
        #[arg(long, allow_hyphen_values = true)]
        bbox: String,
        #[arg(long, default_value = "15")]
        zooms: String,
        #[arg(long)]
        out: PathBuf,
    },
}

#[tokio::main]
async fn main() -> ExitCode {
    let cli = Cli::parse();
    match run_cli(cli).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("error: {msg}");
            ExitCode::from(1)
        }
    }
}

async fn run_cli(cli: Cli) -> Result<(), String> {
    match cli.command {
        Commands::Serve {
            bind,
            mbtiles,
            ui_dir,
        } => {
            let addr: SocketAddr = bind
                .parse()
                .map_err(|e| format!("invalid bind address {bind}: {e}"))?;
            run_server(addr, mbtiles, ui_dir).await
        }
        Commands::Render {
            lat,
            lon,
            heading,
            zoom,
            gpx,
            theme,
            layout,
            mbtiles,
            offline_only,
            out,
        } => {
            validate_coords(lat, lon)?;
            validate_zoom(zoom)?;
            let render_theme = RenderTheme::parse(&theme)
                .ok_or_else(|| format!("unknown theme '{theme}' (use amoled|light)"))?;
            let layout_mode = Bip6LayoutMode::parse(&layout)
                .ok_or_else(|| format!("unknown layout '{layout}' (use solid|overlay)"))?;
            let route_pts = if let Some(gpx_path) = gpx {
                let xml = std::fs::read_to_string(&gpx_path)
                    .map_err(|e| format!("failed to read GPX {}: {e}", gpx_path.display()))?;
                parse_gpx(&xml)?.1
            } else {
                Vec::new()
            };
            let db = match mbtiles {
                Some(p) => Some(MbTilesStore::open_or_init(p)?),
                None => None,
            };
            let rendered = render_map_png(
                GeoPoint { lat, lon },
                heading,
                &route_pts,
                &[],
                zoom,
                render_theme,
                layout_mode,
                db.as_ref(),
                offline_only,
            )?;
            std::fs::write(&out, &rendered.png_bytes)
                .map_err(|e| format!("failed to write PNG {}: {e}", out.display()))?;
            println!(
                "rendered {}x{} 8-bit indexed PNG ({} colors, {} bytes, {:.1} ms) -> {}",
                rendered.width,
                rendered.height,
                rendered.palette_colors,
                rendered.png_bytes.len(),
                rendered.render_ms,
                out.display()
            );
            Ok(())
        }
        Commands::Route {
            from,
            to,
            mode,
            format,
        } => {
            let from_pt = parse_lat_lon_pair(&from)?;
            let to_pt = parse_lat_lon_pair(&to)?;
            let vehicle = VehicleMode::parse(&mode)
                .ok_or_else(|| format!("unknown vehicle mode '{mode}'"))?;
            let r = compute_route(from_pt, to_pt, vehicle).await?;
            if format.eq_ignore_ascii_case("route-pack") {
                let pack = build_route_pack(1, vehicle, &r.points, &r.steps, &r.hazards, 8192)?;
                let json =
                    serde_json::to_string(&pack).map_err(|e| format!("serialize error: {e}"))?;
                println!("{json}");
            } else {
                let summary = serde_json::json!({
                    "engine": r.engine,
                    "mode": r.mode,
                    "points": r.points.len(),
                    "steps": r.steps.len(),
                    "totalDistanceMeters": r.total_distance_m.round(),
                    "totalDurationSeconds": r.total_duration_s.round(),
                });
                println!("{summary}");
            }
            Ok(())
        }
        Commands::RoutePack {
            gpx,
            max_bytes,
            mode,
            out,
        } => {
            let vehicle = VehicleMode::parse(&mode)
                .ok_or_else(|| format!("unknown vehicle mode '{mode}'"))?;
            let xml = std::fs::read_to_string(&gpx)
                .map_err(|e| format!("failed to read GPX {}: {e}", gpx.display()))?;
            let (name, pts) = parse_gpx(&xml)?;
            let steps =
                derive_steps_from_polyline(&pts, if name.is_empty() { "Rute" } else { &name });
            let pack = build_route_pack(1, vehicle, &pts, &steps, &[], max_bytes)?;
            let encoded = serde_json::to_vec(&pack).map_err(|e| format!("serialize error: {e}"))?;
            std::fs::write(&out, &encoded)
                .map_err(|e| format!("failed to write route-pack {}: {e}", out.display()))?;
            println!(
                "route-pack written: {} bytes (max {} bytes) -> {}",
                encoded.len(),
                max_bytes,
                out.display()
            );
            Ok(())
        }
        Commands::Mbtiles { action } => match action {
            MbtilesCmd::Init { out } => {
                let db = MbTilesStore::open_or_init(&out)?;
                let stats = db.stats()?;
                println!(
                    "initialized MBTiles 1.3 ({} tiles) -> {}",
                    stats.tile_count, stats.path
                );
                Ok(())
            }
            MbtilesCmd::Stats { path } => {
                let db = MbTilesStore::open_existing(&path)?;
                let stats = db.stats()?;
                let json = serde_json::to_string_pretty(&stats)
                    .map_err(|e| format!("serialize error: {e}"))?;
                println!("{json}");
                Ok(())
            }
            MbtilesCmd::Bake { bbox, zooms, out } => {
                let parts: Vec<f64> = bbox
                    .split(',')
                    .map(|p| p.trim().parse::<f64>())
                    .collect::<Result<Vec<_>, _>>()
                    .map_err(|_| "bbox must be min_lon,min_lat,max_lon,max_lat".to_string())?;
                if parts.len() != 4 {
                    return Err("bbox must have exactly 4 comma-separated numbers".to_string());
                }
                let (min_lon, min_lat, max_lon, max_lat) = (parts[0], parts[1], parts[2], parts[3]);
                validate_coords(min_lat, min_lon)?;
                validate_coords(max_lat, max_lon)?;
                let zoom_list = parse_zoom_range(&zooms)?;
                let db = MbTilesStore::open_or_init(&out)?;
                let mut saved = 0u64;
                let mut attempted = 0u64;
                for z in zoom_list {
                    let (x0, y0) = lat_lon_to_tile(max_lat, min_lon, z);
                    let (x1, y1) = lat_lon_to_tile(min_lat, max_lon, z);
                    for x in x0..=x1 {
                        for y in y0..=y1 {
                            attempted += 1;
                            if let Ok(bytes) = fetch_tile_online(z, x, y).await
                                && db.put_tile(z, x, y, &bytes).is_ok()
                            {
                                saved += 1;
                            }
                        }
                    }
                }
                println!("baked {saved}/{attempted} tiles -> {}", out.display());
                Ok(())
            }
        },
        Commands::GpxReplay { file, speed, mode } => {
            let vehicle = VehicleMode::parse(&mode)
                .ok_or_else(|| format!("unknown vehicle mode '{mode}'"))?;
            let xml = std::fs::read_to_string(&file)
                .map_err(|e| format!("failed to read GPX {}: {e}", file.display()))?;
            let (name, pts) = parse_gpx(&xml)?;
            let steps =
                derive_steps_from_polyline(&pts, if name.is_empty() { "Rute" } else { &name });
            let route = RouteIndex::build(pts.clone());
            let mut fsm = NavFsm::default();
            let mut payload = NavPayload {
                vehicle,
                ..NavPayload::default()
            };
            let mut frames = Vec::with_capacity(pts.len());
            for (i, pt) in pts.iter().enumerate() {
                let raw_heading = if i + 1 < pts.len() {
                    bearing_deg(*pt, pts[i + 1])
                } else if i > 0 {
                    bearing_deg(pts[i - 1], *pt)
                } else {
                    0.0
                };
                fsm.update_nav(&mut payload, *pt, raw_heading, speed, &route, &steps, &[]);
                frames.push(serde_json::json!({
                    "step": i,
                    "lat": payload.lat,
                    "lon": payload.lon,
                    "heading": (payload.heading * 10.0).round() / 10.0,
                    "headingLocked": payload.heading_locked,
                    "maneuver": payload.maneuver,
                    "distanceToTurn": payload.distance_to_turn.round(),
                    "remainingMeters": payload.total_distance.round(),
                    "instruction": payload.instruction,
                    "haptic": payload.haptic,
                    "audioCue": payload.audio_cue,
                    "wakeHint": payload.wake_hint,
                }));
            }
            let out = serde_json::json!({
                "trackName": name,
                "mode": vehicle,
                "totalMeters": route.total_distance_m().round(),
                "frames": frames,
            });
            let json =
                serde_json::to_string_pretty(&out).map_err(|e| format!("serialize error: {e}"))?;
            println!("{json}");
            Ok(())
        }
        Commands::ParseGmaps { title, text, app } => {
            let payload = parse_gmaps_notification(&GmapsNotificationInput {
                title,
                text,
                subtext: String::new(),
                app,
                distance_to_turn_m: None,
                total_remaining_m: None,
                segment_name: None,
            });
            let json = serde_json::to_string_pretty(&payload)
                .map_err(|e| format!("serialize error: {e}"))?;
            println!("{json}");
            Ok(())
        }
        Commands::ExportTs { out } => {
            let ts = export_typescript_definitions();
            if let Some(parent) = out.parent()
                && !parent.as_os_str().is_empty()
            {
                std::fs::create_dir_all(parent)
                    .map_err(|e| format!("failed to create directory: {e}"))?;
            }
            std::fs::write(&out, &ts)
                .map_err(|e| format!("failed to write {}: {e}", out.display()))?;
            println!(
                "exported TypeScript protocol ({} bytes) -> {}",
                ts.len(),
                out.display()
            );
            Ok(())
        }
    }
}

fn parse_lat_lon_pair(raw: &str) -> Result<GeoPoint, String> {
    let (lat_s, lon_s) = raw
        .split_once(',')
        .ok_or_else(|| format!("expected 'lat,lon', got '{raw}'"))?;
    let lat: f64 = lat_s
        .trim()
        .parse()
        .map_err(|_| format!("invalid latitude in '{raw}'"))?;
    let lon: f64 = lon_s
        .trim()
        .parse()
        .map_err(|_| format!("invalid longitude in '{raw}'"))?;
    validate_coords(lat, lon)?;
    Ok(GeoPoint { lat, lon })
}

fn parse_zoom_range(spec: &str) -> Result<Vec<u8>, String> {
    if let Some((a, b)) = spec.split_once('-') {
        let lo: u8 = a
            .trim()
            .parse()
            .map_err(|_| format!("invalid zoom '{a}'"))?;
        let hi: u8 = b
            .trim()
            .parse()
            .map_err(|_| format!("invalid zoom '{b}'"))?;
        validate_zoom(lo)?;
        validate_zoom(hi)?;
        if lo > hi {
            return Err("zoom range start must be <= end".to_string());
        }
        Ok((lo..=hi).collect())
    } else {
        let z: u8 = spec
            .trim()
            .parse()
            .map_err(|_| format!("invalid zoom '{spec}'"))?;
        validate_zoom(z)?;
        Ok(vec![z])
    }
}
