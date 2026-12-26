use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;

use axum::extract::{Path as AxumPath, Query, State};
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;
use tower_http::cors::CorsLayer;
use tower_http::services::ServeDir;

use crate::protocol::{
    AudioCue, Bip6LayoutMode, GeoPoint, GmapsNotificationInput, HapticPattern, HazardBadge,
    HazardKind, ManeuverType, MbtilesStats, NavPayload, RenderTheme, RoutePack, VehicleMode,
    WakeHint,
};
use crate::renderer::{FrameGateState, fetch_tile_online, render_map_png, should_rerender};
use crate::router::{
    GmapsFilterState, build_route_pack, compute_route, derive_steps_from_polyline,
    parse_gmaps_notification, parse_gpx, search_places,
};
use crate::spatial::{
    NavFsm, RouteIndex, RouteStepMeta, lat_lon_to_tile, validate_coords, validate_zoom,
};
use crate::storage::MbTilesStore;

pub struct AppInner {
    pub payload: NavPayload,
    pub fsm: NavFsm,
    pub route: Option<RouteIndex>,
    pub steps: Vec<RouteStepMeta>,
    pub hazards: Vec<HazardBadge>,
    pub sim_index: usize,
    pub route_pack: Option<RoutePack>,
    pub map_png: Vec<u8>,
    pub last_gate: Option<FrameGateState>,
    pub mbtiles_path: Option<PathBuf>,
    pub gmaps_filter: GmapsFilterState,
}

pub type SharedState = Arc<RwLock<AppInner>>;

impl AppInner {
    pub fn with_default_demo(mbtiles_path: Option<PathBuf>) -> Result<Self, String> {
        // Default Jakarta touring demo track with Motor-Indonesia hazards so Bip 6 simulator works instantly.
        let demo_pts = vec![
            GeoPoint {
                lat: -6.2088,
                lon: 106.8206,
            },
            GeoPoint {
                lat: -6.2062,
                lon: 106.8211,
            },
            GeoPoint {
                lat: -6.2035,
                lon: 106.8216,
            },
            GeoPoint {
                lat: -6.2022,
                lon: 106.8235,
            },
            GeoPoint {
                lat: -6.2016,
                lon: 106.8260,
            },
            GeoPoint {
                lat: -6.2000,
                lon: 106.8284,
            },
            GeoPoint {
                lat: -6.1972,
                lon: 106.8288,
            },
            GeoPoint {
                lat: -6.1950,
                lon: 106.8295,
            },
        ];
        let steps = derive_steps_from_polyline(&demo_pts, "Jl. Jend. Sudirman");
        let hazards = vec![
            HazardBadge {
                kind: HazardKind::RailCrossing,
                label: "Rel KA Sudirman".to_string(),
                distance_meters: 140.0,
                lat: -6.2045,
                lon: 106.8214,
            },
            HazardBadge {
                kind: HazardKind::FuelStation,
                label: "SPBU Pertamina".to_string(),
                distance_meters: 280.0,
                lat: -6.2018,
                lon: 106.8252,
            },
        ];
        let route_idx = RouteIndex::build(demo_pts.clone());
        let pack = build_route_pack(
            1,
            VehicleMode::Motorcycle,
            &demo_pts,
            &steps,
            &hazards,
            8192,
        )?;

        let mut payload = NavPayload {
            route_pack_seq: 1,
            speed_limit: 50,
            ..NavPayload::default()
        };
        let mut fsm = NavFsm::default();
        fsm.update_nav(
            &mut payload,
            demo_pts[0],
            12.0,
            38.0,
            &route_idx,
            &steps,
            &hazards,
        );

        let mbtiles = mbtiles_path
            .as_ref()
            .and_then(|p| MbTilesStore::open_or_init(p).ok());
        let render = render_map_png(
            demo_pts[0],
            payload.heading,
            &demo_pts,
            &hazards,
            payload.zoom,
            payload.theme,
            payload.layout,
            mbtiles.as_ref(),
            true,
        )?;
        payload.map_seq = 1;
        payload.map_bytes = render.png_bytes.len();
        payload.render_ms = (render.render_ms * 100.0).round() / 100.0;

        let last_gate = Some(FrameGateState {
            pos: demo_pts[0],
            heading_deg: payload.heading,
            zoom: payload.zoom,
            theme: payload.theme,
            layout: payload.layout,
            route_pack_seq: 1,
        });

        Ok(Self {
            payload,
            fsm,
            route: Some(route_idx),
            steps,
            hazards,
            sim_index: 0,
            route_pack: Some(pack),
            map_png: render.png_bytes,
            last_gate,
            mbtiles_path,
            gmaps_filter: GmapsFilterState::default(),
        })
    }

    pub fn rerender_if_dirty(&mut self, force: bool) {
        let gate = FrameGateState {
            pos: GeoPoint {
                lat: self.payload.lat,
                lon: self.payload.lon,
            },
            heading_deg: self.payload.heading,
            zoom: self.payload.zoom,
            theme: self.payload.theme,
            layout: self.payload.layout,
            route_pack_seq: self.payload.route_pack_seq,
        };
        if !force && !should_rerender(self.last_gate.as_ref(), &gate) {
            return;
        }
        let route_pts: Vec<GeoPoint> = self
            .route
            .as_ref()
            .map(|r| r.points().to_vec())
            .unwrap_or_default();
        let mbtiles = self
            .mbtiles_path
            .as_ref()
            .and_then(|p| MbTilesStore::open_or_init(p).ok());

        if let Ok(out) = render_map_png(
            gate.pos,
            gate.heading_deg,
            &route_pts,
            &self.hazards,
            gate.zoom,
            gate.theme,
            gate.layout,
            mbtiles.as_ref(),
            true,
        ) {
            self.payload.map_seq = self.payload.map_seq.saturating_add(1);
            self.payload.map_bytes = out.png_bytes.len();
            self.payload.render_ms = (out.render_ms * 100.0).round() / 100.0;
            self.map_png = out.png_bytes;
            self.last_gate = Some(gate);
        }
    }
}

#[derive(Debug, Deserialize)]
struct NavQuery {
    zoom: Option<u8>,
    mode: Option<String>,
    theme: Option<String>,
}

#[derive(Debug, Deserialize)]
struct GpsUpdateReq {
    lat: f64,
    lon: f64,
    #[serde(default)]
    heading: f64,
    #[serde(default)]
    speed_kmh: f64,
}

#[derive(Debug, Deserialize)]
struct GpxUploadReq {
    xml: String,
    #[serde(default)]
    mode: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ModeUpdateReq {
    vehicle: Option<String>,
    layout: Option<String>,
    theme: Option<String>,
    zoom: Option<u8>,
    speed_limit_override: Option<u16>,
}

#[derive(Debug, Deserialize)]
struct BakeReq {
    min_lon: f64,
    min_lat: f64,
    max_lon: f64,
    max_lat: f64,
    #[serde(default = "default_bake_zoom")]
    zoom: u8,
}

#[derive(Debug, Deserialize)]
struct SearchQuery {
    q: String,
}

#[derive(Debug, Deserialize)]
struct RouteReq {
    from_lat: Option<f64>,
    from_lon: Option<f64>,
    to_lat: f64,
    to_lon: f64,
    #[serde(default)]
    mode: Option<String>,
    #[serde(default)]
    label: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ProbeReq {
    #[serde(default)]
    maneuver: Option<String>,
    #[serde(default)]
    distance_m: Option<f64>,
    #[serde(default)]
    street: Option<String>,
}

fn default_bake_zoom() -> u8 {
    15
}

#[derive(Debug, Serialize)]
struct OkResp {
    ok: bool,
    message: String,
}

pub fn build_router(state: SharedState, ui_dir: Option<PathBuf>) -> Router {
    let mut router = Router::new()
        .route("/nav", get(handle_get_nav))
        .route("/map.png", get(handle_get_map))
        .route("/route-pack", get(handle_get_route_pack))
        .route("/tile/{z}/{x}/{y}", get(handle_get_tile))
        .route("/api/state", get(handle_get_state))
        .route("/api/search", get(handle_search))
        .route("/api/route", post(handle_post_route))
        .route("/api/gps", post(handle_post_gps))
        .route("/api/gmaps-notify", post(handle_post_gmaps))
        .route("/api/gmaps-clear", post(handle_post_gmaps_clear))
        .route("/api/probe", post(handle_post_probe))
        .route("/api/gpx", post(handle_post_gpx))
        .route("/api/simulate/step", post(handle_sim_step))
        .route("/api/mode", post(handle_post_mode))
        .route("/api/mbtiles/stats", get(handle_mbtiles_stats))
        .route("/api/mbtiles/bake", post(handle_mbtiles_bake))
        .route("/ui", get(|| async { Redirect::temporary("/ui/") }))
        .route("/", get(|| async { Redirect::temporary("/ui/") }));

    if let Some(dir) = ui_dir
        && dir.exists()
    {
        router = router.nest_service("/ui/", ServeDir::new(dir));
    }

    router.layer(CorsLayer::permissive()).with_state(state)
}

pub async fn run_server(
    bind: SocketAddr,
    mbtiles_path: Option<PathBuf>,
    ui_dir: Option<PathBuf>,
) -> Result<(), String> {
    let inner = AppInner::with_default_demo(mbtiles_path)?;
    let state = Arc::new(RwLock::new(inner));
    let app = build_router(state, ui_dir);

    let listener = tokio::net::TcpListener::bind(bind)
        .await
        .map_err(|e| format!("failed to bind {bind}: {e}"))?;
    println!("bip6-nav-core listening on http://{bind} (UI: http://{bind}/ui/)");

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .map_err(|e| format!("server error: {e}"))
}

async fn shutdown_signal() {
    let _ = tokio::signal::ctrl_c().await;
}

async fn handle_get_nav(
    State(state): State<SharedState>,
    Query(q): Query<NavQuery>,
) -> Json<NavPayload> {
    let mut s = state.write().await;
    let mut changed = false;
    if let Some(z) = q.zoom
        && validate_zoom(z).is_ok()
        && s.payload.zoom != z
    {
        s.payload.zoom = z;
        changed = true;
    }
    if let Some(ref m) = q.mode
        && let Some(layout) = Bip6LayoutMode::parse(m)
        && s.payload.layout != layout
    {
        s.payload.layout = layout;
        changed = true;
    }
    if let Some(ref t) = q.theme
        && let Some(theme) = RenderTheme::parse(t)
        && s.payload.theme != theme
    {
        s.payload.theme = theme;
        changed = true;
    }
    if changed {
        s.rerender_if_dirty(true);
    }
    Json(s.payload.clone())
}

async fn handle_get_map(State(state): State<SharedState>) -> Response {
    let bytes = state.read().await.map_png.clone();
    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "image/png"),
            (header::CACHE_CONTROL, "no-store"),
        ],
        bytes,
    )
        .into_response()
}

async fn handle_get_route_pack(State(state): State<SharedState>) -> Response {
    let pack = state.read().await.route_pack.clone();
    match pack {
        Some(p) => (StatusCode::OK, Json(p)).into_response(),
        None => (
            StatusCode::NOT_FOUND,
            Json(OkResp {
                ok: false,
                message: "no active route-pack".to_string(),
            }),
        )
            .into_response(),
    }
}

async fn handle_get_tile(
    State(state): State<SharedState>,
    AxumPath((z, x, y_raw)): AxumPath<(u8, u32, String)>,
) -> Response {
    let y_str = y_raw.trim_end_matches(".png");
    let Ok(y) = y_str.parse::<u32>() else {
        return StatusCode::BAD_REQUEST.into_response();
    };
    let db_path = state.read().await.mbtiles_path.clone();
    if let Some(path) = db_path.as_ref()
        && let Ok(db) = MbTilesStore::open_or_init(path)
        && let Ok(Some(bytes)) = db.get_tile(z, x, y)
    {
        return (
            StatusCode::OK,
            [
                (header::CONTENT_TYPE, "image/png"),
                (header::CACHE_CONTROL, "public, max-age=604800"),
            ],
            bytes,
        )
            .into_response();
    }
    match fetch_tile_online(z, x, y).await {
        Ok(bytes) => {
            if let Some(path) = db_path.as_ref()
                && let Ok(db) = MbTilesStore::open_or_init(path)
            {
                let _ = db.put_tile(z, x, y, &bytes);
            }
            (
                StatusCode::OK,
                [
                    (header::CONTENT_TYPE, "image/png"),
                    (header::CACHE_CONTROL, "public, max-age=604800"),
                ],
                bytes,
            )
                .into_response()
        }
        Err(_) => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn handle_get_state(State(state): State<SharedState>) -> Json<NavPayload> {
    Json(state.read().await.payload.clone())
}

async fn handle_search(State(state): State<SharedState>, Query(q): Query<SearchQuery>) -> Response {
    let bias = {
        let s = state.read().await;
        Some(GeoPoint {
            lat: s.payload.lat,
            lon: s.payload.lon,
        })
    };
    match search_places(&q.q, bias).await {
        Ok(results) => (StatusCode::OK, Json(results)).into_response(),
        Err(e) => (
            StatusCode::BAD_GATEWAY,
            Json(OkResp {
                ok: false,
                message: e,
            }),
        )
            .into_response(),
    }
}

async fn handle_post_route(
    State(state): State<SharedState>,
    Json(req): Json<RouteReq>,
) -> Response {
    if let Err(e) = validate_coords(req.to_lat, req.to_lon) {
        return (
            StatusCode::BAD_REQUEST,
            Json(OkResp {
                ok: false,
                message: e,
            }),
        )
            .into_response();
    }
    let (cur_lat, cur_lon, cur_mode) = {
        let s = state.read().await;
        (s.payload.lat, s.payload.lon, s.payload.vehicle)
    };
    let from = GeoPoint {
        lat: req.from_lat.unwrap_or(cur_lat),
        lon: req.from_lon.unwrap_or(cur_lon),
    };
    let to = GeoPoint {
        lat: req.to_lat,
        lon: req.to_lon,
    };
    let mode = req
        .mode
        .as_deref()
        .and_then(VehicleMode::parse)
        .unwrap_or(cur_mode);
    let computed = match compute_route(from, to, mode).await {
        Ok(c) => c,
        Err(e) => {
            return (
                StatusCode::BAD_GATEWAY,
                Json(OkResp {
                    ok: false,
                    message: e,
                }),
            )
                .into_response();
        }
    };
    let steps = if computed.steps.is_empty() {
        derive_steps_from_polyline(&computed.points, req.label.as_deref().unwrap_or("Tujuan"))
    } else {
        computed.steps
    };
    let route_idx = RouteIndex::build(computed.points.clone());

    let mut s = state.write().await;
    let next_seq = s.payload.route_pack_seq.saturating_add(1);
    let pack = build_route_pack(next_seq, mode, &computed.points, &steps, &s.hazards, 8192).ok();
    s.route = Some(route_idx.clone());
    s.steps = steps.clone();
    s.sim_index = 0;
    s.route_pack = pack;
    s.payload.vehicle = mode;
    s.payload.route_pack_seq = next_seq;
    let hazards = s.hazards.clone();
    let AppInner { payload, fsm, .. } = &mut *s;
    fsm.reset();
    fsm.update_nav(payload, from, 0.0, 0.0, &route_idx, &steps, &hazards);
    s.rerender_if_dirty(true);
    (StatusCode::OK, Json(s.payload.clone())).into_response()
}

async fn handle_post_gps(
    State(state): State<SharedState>,
    Json(req): Json<GpsUpdateReq>,
) -> Response {
    if let Err(e) = validate_coords(req.lat, req.lon) {
        return (
            StatusCode::BAD_REQUEST,
            Json(OkResp {
                ok: false,
                message: e,
            }),
        )
            .into_response();
    }
    let mut s = state.write().await;
    let route_opt = s.route.clone();
    let steps = s.steps.clone();
    let hazards = s.hazards.clone();
    let AppInner { payload, fsm, .. } = &mut *s;
    if let Some(ref r) = route_opt {
        fsm.update_nav(
            payload,
            GeoPoint {
                lat: req.lat,
                lon: req.lon,
            },
            req.heading,
            req.speed_kmh,
            r,
            &steps,
            &hazards,
        );
    } else {
        payload.lat = req.lat;
        payload.lon = req.lon;
        payload.heading = req.heading;
        payload.speed_kmh = req.speed_kmh;
    }
    s.rerender_if_dirty(false);
    (StatusCode::OK, Json(s.payload.clone())).into_response()
}

async fn handle_post_gmaps(
    State(state): State<SharedState>,
    Json(input): Json<GmapsNotificationInput>,
) -> Json<NavPayload> {
    let mut s = state.write().await;
    let mut parsed = parse_gmaps_notification(&input);
    // Apply Android 15/16 anti-jitter & fake-"Arriving" filter.
    if !s.gmaps_filter.accept(&input, &parsed) {
        return Json(s.payload.clone());
    }
    parsed.lat = s.payload.lat;
    parsed.lon = s.payload.lon;
    parsed.zoom = s.payload.zoom;
    parsed.theme = s.payload.theme;
    parsed.layout = s.payload.layout;
    parsed.map_seq = s.payload.map_seq;
    parsed.map_bytes = s.payload.map_bytes;
    parsed.route_pack_seq = s.payload.route_pack_seq;
    parsed.speed_limit = s.payload.speed_limit;
    s.payload = parsed;
    s.rerender_if_dirty(true);
    Json(s.payload.clone())
}

async fn handle_post_gmaps_clear(State(state): State<SharedState>) -> Json<NavPayload> {
    let mut s = state.write().await;
    s.gmaps_filter.reset();
    if s.payload.source == "gmaps-bridge" || s.payload.source == "waze-bridge" {
        s.payload.active = false;
        s.payload.source = "idle".to_string();
        s.payload.maneuver = ManeuverType::Idle;
        s.payload.distance_to_turn = 0.0;
        s.payload.haptic = HapticPattern::None;
        s.payload.audio_cue = AudioCue::None;
        s.payload.wake_hint = WakeHint::Normal;
        s.payload.instruction = "Navigasi selesai".to_string();
    }
    Json(s.payload.clone())
}

async fn handle_post_probe(
    State(state): State<SharedState>,
    body: Option<Json<ProbeReq>>,
) -> Json<NavPayload> {
    let req = body.map(|b| b.0).unwrap_or(ProbeReq {
        maneuver: None,
        distance_m: None,
        street: None,
    });
    let (maneuver, audio, haptic, label) = match req
        .maneuver
        .as_deref()
        .unwrap_or("turn-right")
        .to_ascii_lowercase()
        .as_str()
    {
        "turn-left" | "left" => (
            ManeuverType::TurnLeft,
            AudioCue::Left,
            HapticPattern::TurnLeft2x,
            "Belok kiri ke ",
        ),
        "uturn" => (
            ManeuverType::Uturn,
            AudioCue::Uturn,
            HapticPattern::Uturn3x,
            "Putar balik di ",
        ),
        "arrive" => (
            ManeuverType::Arrive,
            AudioCue::Arrive,
            HapticPattern::ArriveChime,
            "Tiba di ",
        ),
        _ => (
            ManeuverType::TurnRight,
            AudioCue::Right,
            HapticPattern::TurnRight1xLong,
            "Belok kanan ke ",
        ),
    };
    let street = req
        .street
        .unwrap_or_else(|| "Jl. Sudirman (Probe)".to_string());
    let dist = req.distance_m.unwrap_or(55.0);

    let mut s = state.write().await;
    s.payload.active = true;
    s.payload.source = "probe".to_string();
    s.payload.maneuver = maneuver;
    s.payload.distance_to_turn = dist;
    s.payload.total_distance = dist + 1400.0;
    s.payload.eta_seconds = 300.0;
    s.payload.arrival_time = "5 mnt".to_string();
    s.payload.street_name = street.clone();
    s.payload.next_street = street.clone();
    s.payload.instruction = format!("{label}{street}");
    s.payload.haptic = haptic;
    s.payload.audio_cue = audio;
    s.payload.wake_hint = WakeHint::Boost2000nit;
    s.rerender_if_dirty(true);
    Json(s.payload.clone())
}

async fn handle_post_gpx(
    State(state): State<SharedState>,
    Json(req): Json<GpxUploadReq>,
) -> Response {
    let (name, pts) = match parse_gpx(&req.xml) {
        Ok(v) => v,
        Err(e) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(OkResp {
                    ok: false,
                    message: e,
                }),
            )
                .into_response();
        }
    };
    let mode = req
        .mode
        .as_deref()
        .and_then(VehicleMode::parse)
        .unwrap_or(VehicleMode::Motorcycle);
    let label = if name.is_empty() { "Rute GPX" } else { &name };
    let steps = derive_steps_from_polyline(&pts, label);
    let route_idx = RouteIndex::build(pts.clone());

    let mut s = state.write().await;
    let next_seq = s.payload.route_pack_seq.saturating_add(1);
    let pack = build_route_pack(next_seq, mode, &pts, &steps, &s.hazards, 8192).ok();
    s.route = Some(route_idx.clone());
    s.steps = steps.clone();
    s.sim_index = 0;
    s.route_pack = pack;
    s.payload.vehicle = mode;
    s.payload.route_pack_seq = next_seq;
    let hazards = s.hazards.clone();
    let AppInner { payload, fsm, .. } = &mut *s;
    fsm.reset();
    fsm.update_nav(payload, pts[0], 0.0, 32.0, &route_idx, &steps, &hazards);
    s.rerender_if_dirty(true);
    (StatusCode::OK, Json(s.payload.clone())).into_response()
}

async fn handle_sim_step(State(state): State<SharedState>) -> Json<NavPayload> {
    let mut s = state.write().await;
    if let Some(ref r) = s.route.clone() {
        let pts = r.points();
        if !pts.is_empty() {
            let next_idx = (s.sim_index + 1) % pts.len();
            let prev_pt = pts[s.sim_index.min(pts.len() - 1)];
            let cur_pt = pts[next_idx];
            let heading = crate::spatial::bearing_deg(prev_pt, cur_pt);
            let speed = if next_idx == 2 { 58.0 } else { 36.0 };
            s.sim_index = next_idx;
            let steps = s.steps.clone();
            let hazards = s.hazards.clone();
            let AppInner { payload, fsm, .. } = &mut *s;
            fsm.update_nav(payload, cur_pt, heading, speed, r, &steps, &hazards);
            s.rerender_if_dirty(true);
        }
    }
    Json(s.payload.clone())
}

async fn handle_post_mode(
    State(state): State<SharedState>,
    Json(req): Json<ModeUpdateReq>,
) -> Json<NavPayload> {
    let mut s = state.write().await;
    if let Some(ref v) = req.vehicle
        && let Some(m) = VehicleMode::parse(v)
    {
        s.payload.vehicle = m;
    }
    if let Some(ref l) = req.layout
        && let Some(layout) = Bip6LayoutMode::parse(l)
    {
        s.payload.layout = layout;
    }
    if let Some(ref t) = req.theme
        && let Some(theme) = RenderTheme::parse(t)
    {
        s.payload.theme = theme;
    }
    if let Some(z) = req.zoom
        && validate_zoom(z).is_ok()
    {
        s.payload.zoom = z;
    }
    if let Some(ov) = req.speed_limit_override {
        s.fsm.speed_limit_override = if ov == 0 { None } else { Some(ov) };
        s.payload.speed_limit = ov;
        s.payload.overspeed = ov > 0 && s.payload.speed_kmh > f64::from(ov) + 2.0;
    }
    s.rerender_if_dirty(true);
    Json(s.payload.clone())
}

async fn handle_mbtiles_stats(State(state): State<SharedState>) -> Response {
    let path = state.read().await.mbtiles_path.clone();
    let Some(p) = path else {
        return (
            StatusCode::OK,
            Json(MbtilesStats {
                path: "(none configured)".to_string(),
                tile_count: 0,
                min_zoom: None,
                max_zoom: None,
                file_bytes: 0,
            }),
        )
            .into_response();
    };
    match MbTilesStore::open_or_init(&p).and_then(|db| db.stats()) {
        Ok(st) => (StatusCode::OK, Json(st)).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(OkResp {
                ok: false,
                message: e,
            }),
        )
            .into_response(),
    }
}

async fn handle_mbtiles_bake(
    State(state): State<SharedState>,
    Json(req): Json<BakeReq>,
) -> Response {
    if let Err(e) = validate_zoom(req.zoom) {
        return (
            StatusCode::BAD_REQUEST,
            Json(OkResp {
                ok: false,
                message: e,
            }),
        )
            .into_response();
    }
    let Some(p) = state.read().await.mbtiles_path.clone() else {
        return (
            StatusCode::BAD_REQUEST,
            Json(OkResp {
                ok: false,
                message: "server started without --mbtiles".to_string(),
            }),
        )
            .into_response();
    };
    let (x0, y0) = lat_lon_to_tile(req.max_lat, req.min_lon, req.zoom);
    let (x1, y1) = lat_lon_to_tile(req.min_lat, req.max_lon, req.zoom);
    let mut saved = 0usize;
    let mut attempted = 0usize;
    if let Ok(db) = MbTilesStore::open_or_init(&p) {
        for x in x0..=x1.min(x0 + 8) {
            for y in y0..=y1.min(y0 + 8) {
                attempted += 1;
                if let Ok(bytes) = fetch_tile_online(req.zoom, x, y).await
                    && db.put_tile(req.zoom, x, y, &bytes).is_ok()
                {
                    saved += 1;
                }
            }
        }
    }
    (
        StatusCode::OK,
        Json(OkResp {
            ok: true,
            message: format!("baked {saved}/{attempted} tiles at z{}", req.zoom),
        }),
    )
        .into_response()
}
