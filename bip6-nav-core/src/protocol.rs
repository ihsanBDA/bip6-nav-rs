use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Supported routing vehicle profiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum VehicleMode {
    Car,
    Motorcycle,
    Walk,
    Bus,
}

impl VehicleMode {
    pub fn as_id(self) -> &'static str {
        match self {
            Self::Car => "car",
            Self::Motorcycle => "motorcycle",
            Self::Walk => "walk",
            Self::Bus => "bus",
        }
    }

    pub fn label_id(self) -> &'static str {
        match self {
            Self::Car => "Mobil",
            Self::Motorcycle => "Motor",
            Self::Walk => "Jalan",
            Self::Bus => "Bus",
        }
    }

    pub fn valhalla_costing(self) -> &'static str {
        match self {
            Self::Car => "auto",
            Self::Motorcycle => "motor_scooter",
            Self::Walk => "pedestrian",
            Self::Bus => "bus",
        }
    }

    pub fn osrm_profile(self) -> &'static str {
        match self {
            Self::Car | Self::Motorcycle | Self::Bus => "driving",
            Self::Walk => "foot",
        }
    }

    /// Heading lock threshold (km/h): below this speed GPS bearing jitters wildly.
    pub fn heading_lock_kmh(self) -> f64 {
        match self {
            Self::Walk => 1.2,
            Self::Car | Self::Motorcycle | Self::Bus => 3.0,
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "car" | "mobil" | "auto" => Some(Self::Car),
            "motorcycle" | "motor" | "moto" | "scooter" => Some(Self::Motorcycle),
            "walk" | "jalan" | "foot" | "pedestrian" => Some(Self::Walk),
            "bus" => Some(Self::Bus),
            _ => None,
        }
    }
}

/// Turn maneuver taxonomy shared across Rust core, Android shell, Astryx UI, and Bip 6 watch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum ManeuverType {
    Idle,
    Straight,
    TurnLeft,
    TurnRight,
    SlightLeft,
    SlightRight,
    SharpLeft,
    SharpRight,
    Uturn,
    Roundabout,
    Arrive,
}

impl ManeuverType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Straight => "straight",
            Self::TurnLeft => "turn-left",
            Self::TurnRight => "turn-right",
            Self::SlightLeft => "slight-left",
            Self::SlightRight => "slight-right",
            Self::SharpLeft => "sharp-left",
            Self::SharpRight => "sharp-right",
            Self::Uturn => "uturn",
            Self::Roundabout => "roundabout",
            Self::Arrive => "arrive",
        }
    }
}

/// Haptic Morse vibration patterns for eyes-free Bip 6 navigation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum HapticPattern {
    None,
    Prep150m,
    TurnLeft2x,
    TurnRight1xLong,
    Uturn3x,
    ArriveChime,
    OverspeedPulse,
    HazardWarn,
}

/// Audio cue IDs played via `@zos/media` on Amazfit Bip 6 internal speaker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum AudioCue {
    None,
    Prep,
    Left,
    Right,
    SlightLeft,
    SlightRight,
    Uturn,
    Roundabout,
    Arrive,
    Overspeed,
    Hazard,
    Reroute,
}

/// Motor-Indonesia Hazard Radar categories derived from OSM Overpass tags.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum HazardKind {
    RailCrossing,
    FuelStation,
    SpeedCamera,
    SharpCurve,
}

impl HazardKind {
    pub fn short_badge(self) -> &'static str {
        match self {
            Self::RailCrossing => "REL",
            Self::FuelStation => "SPBU",
            Self::SpeedCamera => "CAM",
            Self::SharpCurve => "TIK",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct HazardBadge {
    pub kind: HazardKind,
    pub label: String,
    pub distance_meters: f64,
    pub lat: f64,
    pub lon: f64,
}

/// Smart Wake-on-Turn AMOLED brightness policy for 2000-nit Bip 6 display.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum WakeHint {
    Dim,
    Normal,
    Boost2000nit,
}

/// Map rendering theme.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum RenderTheme {
    Amoled,
    Light,
}

impl RenderTheme {
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "amoled" | "dark" => Some(Self::Amoled),
            "light" | "day" => Some(Self::Light),
            _ => None,
        }
    }
}

/// Amazfit Bip 6 layout mode (native 390x450 square panel).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum Bip6LayoutMode {
    /// Solid header (94px) + clean map viewport (390x268) + footer (88px) — smallest BLE PNG.
    Solid,
    /// Full-screen map (390x450) with translucent HUD overlays.
    Overlay,
}

impl Bip6LayoutMode {
    pub fn viewport(self) -> (u32, u32) {
        match self {
            Self::Solid => (390, 268),
            Self::Overlay => (390, 450),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Solid => "solid",
            Self::Overlay => "overlay",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "solid" | "hud" => Some(Self::Solid),
            "overlay" | "full" => Some(Self::Overlay),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
pub struct GeoPoint {
    pub lat: f64,
    pub lon: f64,
}

/// Primary telemetry JSON payload served by `GET /nav` and consumed by Bip 6 Side Service.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct NavPayload {
    pub active: bool,
    pub source: String,
    pub maneuver: ManeuverType,
    pub distance_to_turn: f64,
    pub total_distance: f64,
    pub eta_seconds: f64,
    pub speed_kmh: f64,
    pub speed_limit: u16,
    pub overspeed: bool,
    pub off_route: bool,
    pub reroute_requested: bool,
    pub street_name: String,
    pub next_street: String,
    pub instruction: String,
    pub vehicle: VehicleMode,
    pub arrival_time: String,
    pub zoom: u8,
    pub layout: Bip6LayoutMode,
    pub theme: RenderTheme,
    pub heading: f64,
    pub heading_locked: bool,
    pub lat: f64,
    pub lon: f64,
    pub map_seq: u64,
    pub route_pack_seq: u64,
    pub map_bytes: usize,
    pub render_ms: f64,
    pub haptic: HapticPattern,
    pub audio_cue: AudioCue,
    pub wake_hint: WakeHint,
    pub hazards: Vec<HazardBadge>,
    /// Compact fallback breadcrumb points in relative screen pixels `[dx, dy]`.
    pub route_points: Vec<[i32; 2]>,
}

impl Default for NavPayload {
    fn default() -> Self {
        Self {
            active: false,
            source: "idle".to_string(),
            maneuver: ManeuverType::Idle,
            distance_to_turn: 0.0,
            total_distance: 0.0,
            eta_seconds: 0.0,
            speed_kmh: 0.0,
            speed_limit: 0,
            overspeed: false,
            off_route: false,
            reroute_requested: false,
            street_name: String::new(),
            next_street: String::new(),
            instruction: "Siap — buka companion Android atau Astryx UI".to_string(),
            vehicle: VehicleMode::Motorcycle,
            arrival_time: String::new(),
            zoom: 16,
            layout: Bip6LayoutMode::Solid,
            theme: RenderTheme::Amoled,
            heading: 0.0,
            heading_locked: true,
            lat: -6.2088,
            lon: 106.8456,
            map_seq: 0,
            route_pack_seq: 0,
            map_bytes: 0,
            render_ms: 0.0,
            haptic: HapticPattern::None,
            audio_cue: AudioCue::None,
            wake_hint: WakeHint::Normal,
            hazards: Vec::new(),
            route_points: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RoutePackStep {
    /// Index into decoded coordinate array.
    pub i: u32,
    /// Maneuver code string.
    pub m: ManeuverType,
    /// Truncated street/instruction label.
    pub s: String,
    /// Distance to next step (meters).
    pub d: u32,
}

/// Compact quantized delta JSON (`<= 8192 B`) cached on Bip 6 via `@zos/fs` for Phone-Free Failover.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RoutePack {
    pub v: u8,
    pub seq: u64,
    pub mode: VehicleMode,
    pub total_m: u32,
    pub eta_s: u32,
    /// Origin coordinates scaled by 1e5.
    pub o: [i32; 2],
    /// Delta-encoded `[dlat_1e5, dlon_1e5]` flat array: `[dlat0, dlon0, dlat1, dlon1, ...]`.
    pub p: Vec<i32>,
    pub st: Vec<RoutePackStep>,
    pub hz: Vec<[i32; 3]>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct GmapsNotificationInput {
    pub title: String,
    pub text: String,
    #[serde(default)]
    pub subtext: String,
    #[serde(default)]
    pub app: String,
    /// Android 15/16 `ProgressStyle`: `progressSegments[0].length - progress` (meters).
    #[serde(default)]
    pub distance_to_turn_m: Option<i32>,
    /// Android 15/16 `ProgressStyle`: `progressMax - progress` (meters).
    #[serde(default)]
    pub total_remaining_m: Option<i32>,
    /// Road name from `android.progressSegment.name`.
    #[serde(default)]
    pub segment_name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SavedPlace {
    pub id: String,
    pub kind: String,
    pub name: String,
    pub lat: f64,
    pub lon: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MbtilesStats {
    pub path: String,
    pub tile_count: u64,
    pub min_zoom: Option<u8>,
    pub max_zoom: Option<u8>,
    pub file_bytes: u64,
}

/// Export all shared TypeScript type definitions via `ts-rs`.
pub fn export_typescript_definitions() -> String {
    let mut out = String::from(
        "// Auto-generated by `bip6-nav-core export-ts` (ts-rs).\n\
         // Do not edit manually; regenerate from Rust protocol structs.\n\n",
    );
    let defs = [
        VehicleMode::decl(),
        ManeuverType::decl(),
        HapticPattern::decl(),
        AudioCue::decl(),
        HazardKind::decl(),
        HazardBadge::decl(),
        WakeHint::decl(),
        RenderTheme::decl(),
        Bip6LayoutMode::decl(),
        GeoPoint::decl(),
        NavPayload::decl(),
        RoutePackStep::decl(),
        RoutePack::decl(),
        GmapsNotificationInput::decl(),
        SavedPlace::decl(),
        MbtilesStats::decl(),
    ];
    for def in defs {
        out.push_str("export ");
        out.push_str(&def);
        out.push_str("\n\n");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vehicle_mode_lock_thresholds() {
        assert_eq!(VehicleMode::Motorcycle.valhalla_costing(), "motor_scooter");
        assert!((VehicleMode::Motorcycle.heading_lock_kmh() - 3.0).abs() < f64::EPSILON);
        assert!((VehicleMode::Walk.heading_lock_kmh() - 1.2).abs() < f64::EPSILON);
        assert_eq!(VehicleMode::parse("motor"), Some(VehicleMode::Motorcycle));
        assert_eq!(VehicleMode::parse("unknown"), None);
    }

    #[test]
    fn export_ts_contains_nav_payload() {
        let ts = export_typescript_definitions();
        assert!(ts.contains("export type NavPayload"));
        assert!(ts.contains("export type RoutePack"));
        assert!(ts.contains("export type HapticPattern"));
        assert!(ts.contains("boost2000nit") || ts.contains("boost_2000nit"));
    }
}
