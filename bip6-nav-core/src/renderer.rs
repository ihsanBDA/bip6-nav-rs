use std::io::Cursor;
use std::time::{Duration, Instant};

use color_quant::NeuQuant;
use tiny_skia::{Color, LineCap, LineJoin, Paint, PathBuilder, Pixmap, Stroke, Transform};

use crate::protocol::{Bip6LayoutMode, GeoPoint, HazardBadge, HazardKind, RenderTheme};
use crate::spatial::{angle_diff_deg, haversine_m, lat_lon_to_tile, lat_lon_to_world_px};
use crate::storage::MbTilesStore;

const TILE_SIZE: f64 = 256.0;
const USER_AGENT: &str = "Bip6NavRs/0.1 (+https://github.com/just-era/amazfit-balance2-nav)";

/// Last rendered camera frame state for the Smart Dirty-Frame Gate.
#[derive(Debug, Clone)]
pub struct FrameGateState {
    pub pos: GeoPoint,
    pub heading_deg: f64,
    pub zoom: u8,
    pub theme: RenderTheme,
    pub layout: Bip6LayoutMode,
    pub route_pack_seq: u64,
}

/// Smart Dirty-Frame Gate: skip re-rendering/BLE transfer if change is imperceptible.
pub fn should_rerender(prev: Option<&FrameGateState>, next: &FrameGateState) -> bool {
    let Some(p) = prev else {
        return true;
    };
    if p.zoom != next.zoom
        || p.theme != next.theme
        || p.layout != next.layout
        || p.route_pack_seq != next.route_pack_seq
    {
        return true;
    }
    let moved_m = haversine_m(p.pos, next.pos);
    let turn_deg = angle_diff_deg(p.heading_deg, next.heading_deg).abs();
    moved_m >= 8.0 || turn_deg >= 12.0
}

#[derive(Debug, Clone)]
pub struct RenderOutput {
    pub png_bytes: Vec<u8>,
    pub width: u32,
    pub height: u32,
    pub render_ms: f64,
    pub palette_colors: usize,
}

/// Render a Bip 6 native viewport (`390x268` solid or `390x450` overlay) as an 8-bit Indexed PNG.
#[allow(clippy::too_many_arguments)]
pub fn render_map_png(
    pos: GeoPoint,
    heading_deg: f64,
    route: &[GeoPoint],
    hazards: &[HazardBadge],
    zoom: u8,
    theme: RenderTheme,
    layout: Bip6LayoutMode,
    mbtiles: Option<&MbTilesStore>,
    offline_only: bool,
) -> Result<RenderOutput, String> {
    let started = Instant::now();
    let (width, height) = layout.viewport();
    let mut pixmap = Pixmap::new(width, height)
        .ok_or_else(|| format!("failed to allocate {width}x{height} pixmap"))?;

    // Pure pitch-black (#000000) for AMOLED 2000-nit power savings & maximum outdoor contrast.
    let bg = match theme {
        RenderTheme::Amoled => Color::from_rgba8(0, 0, 0, 255),
        RenderTheme::Light => Color::from_rgba8(232, 236, 239, 255),
    };
    pixmap.fill(bg);

    let cx = f64::from(width) * 0.5;
    let cy = match layout {
        Bip6LayoutMode::Solid => f64::from(height) * 0.62,
        Bip6LayoutMode::Overlay => f64::from(height) * 0.58,
    };

    let (user_wx, user_wy) = lat_lon_to_world_px(pos.lat, pos.lon, zoom);
    let (center_tx, center_ty) = lat_lon_to_tile(pos.lat, pos.lon, zoom);
    let max_tile = (1u32 << zoom).saturating_sub(1);

    let mut tiles_drawn = 0usize;
    let tile_rot = Transform::from_translate(-cx as f32, -cy as f32)
        .post_rotate((-heading_deg) as f32)
        .post_translate(cx as f32, cy as f32);

    for dx in -1i32..=1 {
        for dy in -1i32..=1 {
            let tx_i = center_tx as i64 + i64::from(dx);
            let ty_i = center_ty as i64 + i64::from(dy);
            if tx_i < 0 || ty_i < 0 || tx_i > i64::from(max_tile) || ty_i > i64::from(max_tile) {
                continue;
            }
            let tx = tx_i as u32;
            let ty = ty_i as u32;

            let cached = mbtiles.and_then(|db| db.get_tile(zoom, tx, ty).ok().flatten());
            let tile_bytes = cached;
            let _ = offline_only;

            if let Some(bytes) = tile_bytes
                && let Ok(img) = image::load_from_memory(&bytes)
            {
                let mut rgba = img.to_rgba8();
                if theme == RenderTheme::Amoled {
                    apply_amoled_lut(rgba.as_mut());
                }
                if let Some(tile_pm) =
                    tiny_skia::PixmapRef::from_bytes(rgba.as_raw(), rgba.width(), rgba.height())
                {
                    let draw_x = (f64::from(tx) * TILE_SIZE - user_wx + cx) as f32;
                    let draw_y = (f64::from(ty) * TILE_SIZE - user_wy + cy) as f32;
                    let paint = tiny_skia::PixmapPaint::default();
                    let tf = Transform::from_translate(draw_x, draw_y).post_concat(tile_rot);
                    pixmap.draw_pixmap(0, 0, tile_pm, &paint, tf, None);
                    tiles_drawn += 1;
                }
            }
        }
    }

    // Crisp tactical vector grid fallback when offline without MBTiles cached yet.
    if tiles_drawn == 0 {
        draw_tactical_grid(&mut pixmap, user_wx, user_wy, cx, cy, tile_rot, theme);
    }

    // Draw high-contrast route casing + neon cyan polyline.
    if route.len() >= 2 {
        let mut pb = PathBuilder::new();
        let mut started_path = false;
        for pt in route {
            let (wx, wy) = lat_lon_to_world_px(pt.lat, pt.lon, zoom);
            let sx = (wx - user_wx + cx) as f32;
            let sy = (wy - user_wy + cy) as f32;
            if (sx - cx as f32).abs() > 900.0 || (sy - cy as f32).abs() > 900.0 {
                started_path = false;
                continue;
            }
            if !started_path {
                pb.move_to(sx, sy);
                started_path = true;
            } else {
                pb.line_to(sx, sy);
            }
        }
        if let Some(path) = pb.finish() {
            let mut casing = Paint {
                anti_alias: true,
                ..Paint::default()
            };
            casing.set_color(if theme == RenderTheme::Amoled {
                Color::from_rgba8(0, 56, 86, 255)
            } else {
                Color::from_rgba8(11, 37, 69, 255)
            });
            let casing_stroke = Stroke {
                width: 11.0,
                line_cap: LineCap::Round,
                line_join: LineJoin::Round,
                ..Stroke::default()
            };
            pixmap.stroke_path(&path, &casing, &casing_stroke, tile_rot, None);

            let mut line = Paint {
                anti_alias: true,
                ..Paint::default()
            };
            line.set_color(if theme == RenderTheme::Amoled {
                Color::from_rgba8(0, 229, 255, 255)
            } else {
                Color::from_rgba8(26, 115, 232, 255)
            });
            let line_stroke = Stroke {
                width: 6.5,
                line_cap: LineCap::Round,
                line_join: LineJoin::Round,
                ..Stroke::default()
            };
            pixmap.stroke_path(&path, &line, &line_stroke, tile_rot, None);
        }
    }

    // Draw Motor-Indonesia Hazard Radar markers directly on map layer.
    for hz in hazards.iter().take(6) {
        let (wx, wy) = lat_lon_to_world_px(hz.lat, hz.lon, zoom);
        let sx = (wx - user_wx + cx) as f32;
        let sy = (wy - user_wy + cy) as f32;
        let mut pb = PathBuilder::new();
        pb.push_circle(sx, sy, 7.0);
        if let Some(circle) = pb.finish() {
            let mut paint = Paint {
                anti_alias: true,
                ..Paint::default()
            };
            let c = match hz.kind {
                HazardKind::RailCrossing => Color::from_rgba8(255, 82, 82, 255),
                HazardKind::FuelStation => Color::from_rgba8(255, 193, 7, 255),
                HazardKind::SpeedCamera => Color::from_rgba8(255, 64, 129, 255),
                HazardKind::SharpCurve => Color::from_rgba8(255, 145, 0, 255),
            };
            paint.set_color(c);
            pixmap.fill_path(
                &circle,
                &paint,
                tiny_skia::FillRule::Winding,
                tile_rot,
                None,
            );
        }
    }

    // Draw crisp heading-up user chevron marker at screen anchor `(cx, cy)`.
    draw_position_chevron(&mut pixmap, cx as f32, cy as f32, theme);

    // Pure-Rust MIT 8-bit Indexed Palette PNG encoder (`color_quant::NeuQuant` + `png`).
    let palette_colors = 48usize;
    let png_bytes = encode_indexed_png(pixmap.data(), width, height, palette_colors)?;
    let render_ms = started.elapsed().as_secs_f64() * 1000.0;

    Ok(RenderOutput {
        png_bytes,
        width,
        height,
        render_ms,
        palette_colors,
    })
}

/// High-contrast AMOLED Pitch-Black LUT: turns bright white map tiles into dark neon roads.
fn apply_amoled_lut(rgba: &mut [u8]) {
    for px in rgba.as_chunks_mut::<4>().0 {
        let r = f32::from(px[0]);
        let g = f32::from(px[1]);
        let b = f32::from(px[2]);
        let luma = 0.299 * r + 0.587 * g + 0.114 * b;
        if luma > 225.0 {
            // Land/background -> true pitch-black AMOLED (#000000) to save battery.
            px[0] = 0;
            px[1] = 0;
            px[2] = 0;
        } else {
            let inv = (255.0 - luma) * 0.72;
            px[0] = (inv * 0.55).clamp(0.0, 255.0) as u8;
            px[1] = (inv * 0.72).clamp(0.0, 255.0) as u8;
            px[2] = (inv * 0.92).clamp(0.0, 255.0) as u8;
        }
    }
}

fn draw_tactical_grid(
    pixmap: &mut Pixmap,
    user_wx: f64,
    user_wy: f64,
    cx: f64,
    cy: f64,
    tile_rot: Transform,
    theme: RenderTheme,
) {
    let mut grid_paint = Paint {
        anti_alias: true,
        ..Paint::default()
    };
    grid_paint.set_color(if theme == RenderTheme::Amoled {
        Color::from_rgba8(20, 42, 62, 255)
    } else {
        Color::from_rgba8(202, 212, 222, 255)
    });
    let major_stroke = Stroke {
        width: 1.5,
        ..Stroke::default()
    };
    let step = 64.0_f64;
    let ox = -(user_wx % step);
    let oy = -(user_wy % step);
    let mut pb = PathBuilder::new();
    for i in -6..=10 {
        let gx = (cx + ox + f64::from(i) * step) as f32;
        pb.move_to(gx, -220.0);
        pb.line_to(gx, 720.0);
    }
    for j in -6..=10 {
        let gy = (cy + oy + f64::from(j) * step) as f32;
        pb.move_to(-220.0, gy);
        pb.line_to(640.0, gy);
    }
    if let Some(path) = pb.finish() {
        pixmap.stroke_path(&path, &grid_paint, &major_stroke, tile_rot, None);
    }
}

fn draw_position_chevron(pixmap: &mut Pixmap, cx: f32, cy: f32, theme: RenderTheme) {
    let mut halo_pb = PathBuilder::new();
    halo_pb.push_circle(cx, cy, 17.0);
    if let Some(h) = halo_pb.finish() {
        let mut paint = Paint {
            anti_alias: true,
            ..Paint::default()
        };
        paint.set_color(if theme == RenderTheme::Amoled {
            Color::from_rgba8(0, 229, 255, 85)
        } else {
            Color::from_rgba8(26, 115, 232, 75)
        });
        pixmap.fill_path(
            &h,
            &paint,
            tiny_skia::FillRule::Winding,
            Transform::identity(),
            None,
        );
    }

    let mut pb = PathBuilder::new();
    pb.move_to(cx, cy - 14.0);
    pb.line_to(cx + 10.5, cy + 10.0);
    pb.line_to(cx, cy + 5.0);
    pb.line_to(cx - 10.5, cy + 10.0);
    pb.close();
    if let Some(arrow) = pb.finish() {
        let mut fill = Paint {
            anti_alias: true,
            ..Paint::default()
        };
        fill.set_color(Color::from_rgba8(0, 230, 118, 255));
        pixmap.fill_path(
            &arrow,
            &fill,
            tiny_skia::FillRule::Winding,
            Transform::identity(),
            None,
        );

        let mut stroke_paint = Paint {
            anti_alias: true,
            ..Paint::default()
        };
        stroke_paint.set_color(Color::WHITE);
        let stroke = Stroke {
            width: 2.2,
            line_join: LineJoin::Round,
            ..Stroke::default()
        };
        pixmap.stroke_path(&arrow, &stroke_paint, &stroke, Transform::identity(), None);
    }
}

/// Encode RGBA8 pixels into a compact 8-bit Indexed Palette PNG using pure-Rust `color_quant`.
pub fn encode_indexed_png(
    rgba_bytes: &[u8],
    width: u32,
    height: u32,
    max_colors: usize,
) -> Result<Vec<u8>, String> {
    let nq = NeuQuant::new(10, max_colors.clamp(8, 256), rgba_bytes);
    let palette_rgba = nq.color_map_rgba();
    let mut palette_rgb = Vec::with_capacity((palette_rgba.len() / 4) * 3);
    for c in palette_rgba.as_chunks::<4>().0 {
        palette_rgb.push(c[0]);
        palette_rgb.push(c[1]);
        palette_rgb.push(c[2]);
    }

    let mut indices = Vec::with_capacity((width * height) as usize);
    for px in rgba_bytes.as_chunks::<4>().0 {
        indices.push(nq.index_of(px) as u8);
    }

    let mut out = Vec::with_capacity(16_384);
    {
        let mut encoder = png::Encoder::new(Cursor::new(&mut out), width, height);
        encoder.set_color(png::ColorType::Indexed);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_compression(png::Compression::Best);
        encoder.set_palette(palette_rgb);
        let mut writer = encoder
            .write_header()
            .map_err(|e| format!("PNG header encode error: {e}"))?;
        writer
            .write_image_data(&indices)
            .map_err(|e| format!("PNG data encode error: {e}"))?;
    }
    Ok(out)
}

/// Async tile fetcher with OSM -> CartoDB Dark/Voyager -> OpenTopoMap fallback.
pub async fn fetch_tile_online(z: u8, x: u32, y: u32) -> Result<Vec<u8>, String> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(6))
        .user_agent(USER_AGENT)
        .build()
        .map_err(|e| format!("tile client init failed: {e}"))?;

    let host = ['a', 'b', 'c', 'd'][((x + y) as usize) % 4];
    let urls = [
        format!("https://tile.openstreetmap.org/{z}/{x}/{y}.png"),
        format!("https://{host}.basemaps.cartocdn.com/rastertiles/voyager/{z}/{x}/{y}.png"),
        format!("https://tile.opentopomap.org/{z}/{x}/{y}.png"),
    ];

    for url in urls {
        if let Ok(resp) = client.get(&url).send().await
            && resp.status().is_success()
            && let Ok(bytes) = resp.bytes().await
            && bytes.len() > 100
        {
            return Ok(bytes.to_vec());
        }
    }
    Err(format!("all tile providers failed for {z}/{x}/{y}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn render_amoled_solid_is_390x268_indexed_under_20kb() {
        let route = vec![
            GeoPoint {
                lat: -6.2088,
                lon: 106.8206,
            },
            GeoPoint {
                lat: -6.2055,
                lon: 106.8214,
            },
            GeoPoint {
                lat: -6.2020,
                lon: 106.8240,
            },
        ];
        let out = render_map_png(
            route[0],
            35.0,
            &route,
            &[],
            16,
            RenderTheme::Amoled,
            Bip6LayoutMode::Solid,
            None,
            true,
        )
        .expect("render png");

        assert_eq!(out.width, 390);
        assert_eq!(out.height, 268);
        assert!(out.png_bytes.starts_with(b"\x89PNG\r\n\x1a\n"));
        assert!(
            out.png_bytes.len() <= 20_480,
            "PNG exceeds 20KB budget: {}B",
            out.png_bytes.len()
        );
        // PNG IHDR color type byte (offset 25) must be 3 (Indexed palette).
        assert_eq!(out.png_bytes[25], 3);
    }

    #[test]
    fn dirty_frame_gate_skips_tiny_jitter() {
        let base = FrameGateState {
            pos: GeoPoint {
                lat: -6.2000,
                lon: 106.8200,
            },
            heading_deg: 90.0,
            zoom: 16,
            theme: RenderTheme::Amoled,
            layout: Bip6LayoutMode::Solid,
            route_pack_seq: 1,
        };
        let jitter = FrameGateState {
            pos: GeoPoint {
                lat: -6.20002,
                lon: 106.82001,
            },
            heading_deg: 94.0,
            ..base.clone()
        };
        let moved = FrameGateState {
            pos: GeoPoint {
                lat: -6.2005,
                lon: 106.8200,
            },
            ..base.clone()
        };
        assert!(!should_rerender(Some(&base), &jitter));
        assert!(should_rerender(Some(&base), &moved));
    }
}
