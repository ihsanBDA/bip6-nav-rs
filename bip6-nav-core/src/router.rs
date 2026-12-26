use std::time::Duration;

use quick_xml::Reader;
use quick_xml::events::Event;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::protocol::{
    AudioCue, GeoPoint, GmapsNotificationInput, HapticPattern, HazardBadge, HazardKind,
    ManeuverType, NavPayload, RoutePack, RoutePackStep, VehicleMode, WakeHint,
};
use crate::spatial::{
    RouteStepMeta, angle_diff_deg, bearing_deg, haversine_m, indonesian_instruction,
    maneuver_from_angle, simplify_douglas_peucker, truncate_chars, validate_coords,
};

const USER_AGENT: &str = "Bip6NavRs/0.1 (+https://github.com/just-era/amazfit-balance2-nav)";

#[derive(Debug, Clone)]
pub struct ComputedRoute {
    pub engine: String,
    pub mode: VehicleMode,
    pub points: Vec<GeoPoint>,
    pub steps: Vec<RouteStepMeta>,
    pub total_distance_m: f64,
    pub total_duration_s: f64,
    pub hazards: Vec<HazardBadge>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaceSuggestion {
    pub name: String,
    pub subtitle: String,
    pub lat: f64,
    pub lon: f64,
}

/// Live destination autocomplete via Photon (location-biased) with Nominatim Indonesia fallback.
pub async fn search_places(
    query: &str,
    bias: Option<GeoPoint>,
) -> Result<Vec<PlaceSuggestion>, String> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return Ok(Vec::new());
    }
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(6))
        .user_agent(USER_AGENT)
        .build()
        .map_err(|e| format!("search HTTP client init failed: {e}"))?;

    // 1. Photon autocomplete (fast partial matching)
    let mut photon_params: Vec<(&str, String)> =
        vec![("q", trimmed.to_string()), ("limit", "6".to_string())];
    if let Some(b) = bias {
        photon_params.push(("lat", b.lat.to_string()));
        photon_params.push(("lon", b.lon.to_string()));
    }
    if let Ok(resp) = client
        .get("https://photon.komoot.io/api/")
        .query(&photon_params)
        .send()
        .await
        && resp.status().is_success()
        && let Ok(val) = resp.json::<serde_json::Value>().await
        && let Some(features) = val.get("features").and_then(|v| v.as_array())
    {
        let mut results = Vec::new();
        for f in features {
            let Some(coords) = f
                .pointer("/geometry/coordinates")
                .and_then(|v| v.as_array())
            else {
                continue;
            };
            let (Some(lon), Some(lat)) = (
                coords.first().and_then(|v| v.as_f64()),
                coords.get(1).and_then(|v| v.as_f64()),
            ) else {
                continue;
            };
            let props = f.get("properties");
            let name = props
                .and_then(|p| p.get("name"))
                .and_then(|v| v.as_str())
                .filter(|s| !s.trim().is_empty())
                .or_else(|| {
                    props
                        .and_then(|p| p.get("street"))
                        .and_then(|v| v.as_str())
                        .filter(|s| !s.trim().is_empty())
                })
                .unwrap_or(trimmed);
            let mut sub_parts = Vec::new();
            for key in ["street", "district", "city", "county", "state", "country"] {
                if let Some(s) = props
                    .and_then(|p| p.get(key))
                    .and_then(|v| v.as_str())
                    .filter(|s| !s.trim().is_empty() && *s != name)
                    && !sub_parts.contains(&s)
                {
                    sub_parts.push(s);
                }
            }
            let subtitle = if sub_parts.is_empty() {
                format!("{lat:.5}, {lon:.5}")
            } else {
                truncate_chars(&sub_parts.join(", "), 64)
            };
            results.push(PlaceSuggestion {
                name: truncate_chars(name, 48),
                subtitle,
                lat,
                lon,
            });
        }
        if !results.is_empty() {
            return Ok(results);
        }
    }

    // 2. Fallback: Nominatim (Indonesia prioritized)
    let nom_params = [
        ("format", "json"),
        ("limit", "6"),
        ("countrycodes", "id"),
        ("q", trimmed),
    ];
    let resp = client
        .get("https://nominatim.openstreetmap.org/search")
        .query(&nom_params)
        .send()
        .await
        .map_err(|e| format!("Nominatim search error: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("Nominatim HTTP {}", resp.status()));
    }
    let arr: Vec<serde_json::Value> = resp
        .json()
        .await
        .map_err(|e| format!("Nominatim decode error: {e}"))?;
    let mut out = Vec::new();
    for item in arr {
        let (Some(lat), Some(lon)) = (
            item.get("lat")
                .and_then(|v| v.as_str())
                .and_then(|s| s.parse::<f64>().ok()),
            item.get("lon")
                .and_then(|v| v.as_str())
                .and_then(|s| s.parse::<f64>().ok()),
        ) else {
            continue;
        };
        let display = item
            .get("display_name")
            .and_then(|v| v.as_str())
            .unwrap_or(trimmed);
        let name = display.split(',').next().unwrap_or(display).trim();
        out.push(PlaceSuggestion {
            name: truncate_chars(name, 48),
            subtitle: truncate_chars(display, 64),
            lat,
            lon,
        });
    }
    Ok(out)
}

/// Parse GPX file into coordinates and optional track name (supports Unicode track names).
pub fn parse_gpx(xml: &str) -> Result<(String, Vec<GeoPoint>), String> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);
    let mut buf = Vec::new();
    let mut pts = Vec::new();
    let mut in_name = false;
    let mut track_name = String::new();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => {
                let tag = e.name();
                if tag.as_ref() == b"trkpt" || tag.as_ref() == b"rtept" || tag.as_ref() == b"wpt" {
                    if let Some(pt) = parse_lat_lon_attrs(&e)? {
                        pts.push(pt);
                    }
                } else if tag.as_ref() == b"name" && track_name.is_empty() {
                    in_name = true;
                }
            }
            Ok(Event::Empty(e)) => {
                let tag = e.name();
                if (tag.as_ref() == b"trkpt" || tag.as_ref() == b"rtept" || tag.as_ref() == b"wpt")
                    && let Some(pt) = parse_lat_lon_attrs(&e)?
                {
                    pts.push(pt);
                }
            }
            Ok(Event::Text(t)) if in_name => {
                if let Ok(decoded) = t.unescape() {
                    track_name = decoded.into_owned();
                }
            }
            Ok(Event::End(e)) if e.name().as_ref() == b"name" => {
                in_name = false;
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(format!("invalid GPX XML: {e}")),
            _ => {}
        }
        buf.clear();
    }

    if pts.is_empty() {
        return Err("GPX file contains no track/route points".to_string());
    }
    Ok((track_name, pts))
}

fn parse_lat_lon_attrs(e: &quick_xml::events::BytesStart<'_>) -> Result<Option<GeoPoint>, String> {
    let mut lat = None;
    let mut lon = None;
    for attr in e.attributes().flatten() {
        match attr.key.as_ref() {
            b"lat" => {
                let v = String::from_utf8_lossy(&attr.value);
                lat = v.trim().parse::<f64>().ok();
            }
            b"lon" => {
                let v = String::from_utf8_lossy(&attr.value);
                lon = v.trim().parse::<f64>().ok();
            }
            _ => {}
        }
    }
    if let (Some(la), Some(lo)) = (lat, lon) {
        validate_coords(la, lo)?;
        Ok(Some(GeoPoint { lat: la, lon: lo }))
    } else {
        Ok(None)
    }
}

/// Derive turn maneuver steps from a raw polyline (used for GPX import & fallback routes).
pub fn derive_steps_from_polyline(points: &[GeoPoint], base_street: &str) -> Vec<RouteStepMeta> {
    if points.len() < 2 {
        return Vec::new();
    }
    let mut steps = vec![RouteStepMeta {
        index: 0,
        maneuver: ManeuverType::Straight,
        street: truncate_chars(base_street, 40),
        speed_limit_kmh: 50,
    }];

    for i in 1..(points.len() - 1) {
        let b1 = bearing_deg(points[i - 1], points[i]);
        let b2 = bearing_deg(points[i], points[i + 1]);
        let delta = angle_diff_deg(b1, b2);
        let m = maneuver_from_angle(delta);
        if m != ManeuverType::Straight {
            steps.push(RouteStepMeta {
                index: i,
                maneuver: m,
                street: truncate_chars(base_street, 40),
                speed_limit_kmh: if delta.abs() > 80.0 { 30 } else { 50 },
            });
        }
    }

    steps.push(RouteStepMeta {
        index: points.len() - 1,
        maneuver: ManeuverType::Arrive,
        street: truncate_chars(base_street, 40),
        speed_limit_kmh: 30,
    });
    steps
}

/// Build a compact delta-encoded `RoutePack` guaranteed `<= max_bytes` (default `8192 B`) for Bip 6 Failover.
pub fn build_route_pack(
    seq: u64,
    mode: VehicleMode,
    points: &[GeoPoint],
    steps: &[RouteStepMeta],
    hazards: &[HazardBadge],
    max_bytes: usize,
) -> Result<RoutePack, String> {
    if points.is_empty() {
        return Err("cannot build route-pack from empty points".to_string());
    }
    let total_m: f64 = points.windows(2).map(|w| haversine_m(w[0], w[1])).sum();
    let speed_mps = match mode {
        VehicleMode::Walk => 1.35,
        VehicleMode::Bus => 7.5,
        VehicleMode::Motorcycle => 10.5,
        VehicleMode::Car => 11.5,
    };
    let eta_s = (total_m / speed_mps).round().max(1.0) as u32;

    let mut tol = 5.0;
    for _ in 0..10 {
        let simplified = simplify_douglas_peucker(points, tol);
        let origin = [
            (simplified[0].lat * 1e5).round() as i32,
            (simplified[0].lon * 1e5).round() as i32,
        ];
        let mut flat = Vec::with_capacity((simplified.len() - 1) * 2);
        let mut prev_la = origin[0];
        let mut prev_lo = origin[1];
        for pt in &simplified[1..] {
            let la = (pt.lat * 1e5).round() as i32;
            let lo = (pt.lon * 1e5).round() as i32;
            flat.push(la - prev_la);
            flat.push(lo - prev_lo);
            prev_la = la;
            prev_lo = lo;
        }

        let packed_steps: Vec<RoutePackStep> = steps
            .iter()
            .take(24)
            .map(|s| RoutePackStep {
                i: s.index.min(simplified.len().saturating_sub(1)) as u32,
                m: s.maneuver,
                s: truncate_chars(&s.street, 20),
                d: 0,
            })
            .collect();

        let packed_hazards: Vec<[i32; 3]> = hazards
            .iter()
            .take(12)
            .map(|h| {
                let code = match h.kind {
                    HazardKind::RailCrossing => 1,
                    HazardKind::FuelStation => 2,
                    HazardKind::SpeedCamera => 3,
                    HazardKind::SharpCurve => 4,
                };
                [
                    code,
                    (h.lat * 1e5).round() as i32,
                    (h.lon * 1e5).round() as i32,
                ]
            })
            .collect();

        let pack = RoutePack {
            v: 1,
            seq,
            mode,
            total_m: total_m.round() as u32,
            eta_s,
            o: origin,
            p: flat,
            st: packed_steps,
            hz: packed_hazards,
        };
        let encoded =
            serde_json::to_vec(&pack).map_err(|e| format!("failed to encode route-pack: {e}"))?;
        if encoded.len() <= max_bytes {
            return Ok(pack);
        }
        tol *= 2.0;
    }

    // Extreme fallback: origin + destination only.
    let first = points[0];
    let last = points[points.len() - 1];
    let o = [
        (first.lat * 1e5).round() as i32,
        (first.lon * 1e5).round() as i32,
    ];
    let end = [
        (last.lat * 1e5).round() as i32,
        (last.lon * 1e5).round() as i32,
    ];
    Ok(RoutePack {
        v: 1,
        seq,
        mode,
        total_m: total_m.round() as u32,
        eta_s,
        o,
        p: vec![end[0] - o[0], end[1] - o[1]],
        st: vec![RoutePackStep {
            i: 1,
            m: ManeuverType::Arrive,
            s: "Tujuan".to_string(),
            d: total_m.round() as u32,
        }],
        hz: Vec::new(),
    })
}

/// Stateful anti-jitter & false-"Arriving" filter adapted from battle-tested Android 15/16 G-Maps behavior.
#[derive(Debug, Clone, Default)]
pub struct GmapsFilterState {
    last_instruction: String,
    last_good_meters: i32,
}

impl GmapsFilterState {
    pub fn reset(&mut self) {
        self.last_instruction.clear();
        self.last_good_meters = -1;
    }

    /// Returns `true` if this parsed notification update is trustworthy and should be published.
    pub fn accept(&mut self, input: &GmapsNotificationInput, parsed: &NavPayload) -> bool {
        let lower_instr = input.title.trim().to_lowercase();
        if lower_instr.starts_with("starting") || lower_instr.starts_with("memulai") {
            return false;
        }
        // Maps fakes "Arriving" right at route start; only believe it when genuinely <= 80 m left.
        if parsed.maneuver == ManeuverType::Arrive {
            let rem = input
                .total_remaining_m
                .unwrap_or_else(|| parsed.total_distance.round() as i32);
            if rem <= 0 || rem > 80 {
                return false;
            }
        }

        let instr_changed = parsed.instruction != self.last_instruction;
        let meters = parsed.distance_to_turn.round() as i32;

        // Reject degenerate distance glitches (e.g. 43 km -> 15 m within milliseconds) while same maneuver.
        if !instr_changed && self.last_good_meters > 0 && meters >= 0 {
            let implausible =
                meters < self.last_good_meters / 4 || meters > self.last_good_meters + 150;
            if implausible {
                return false;
            }
        }

        self.last_instruction = parsed.instruction.clone();
        if meters > 10 {
            self.last_good_meters = meters;
        } else if instr_changed {
            self.last_good_meters = -1;
        }
        true
    }
}

/// Parse Google Maps / Waze Android notification text (Indonesian & English) into `NavPayload`.
pub fn parse_gmaps_notification(input: &GmapsNotificationInput) -> NavPayload {
    let combined = format!("{} {} {}", input.title, input.text, input.subtext);
    let lower = combined.to_lowercase();

    let maneuver = if lower.contains("putar balik")
        || lower.contains("u-turn")
        || lower.contains("uturn")
    {
        ManeuverType::Uturn
    } else if lower.contains("bundaran") || lower.contains("roundabout") {
        ManeuverType::Roundabout
    } else if lower.contains("tiba")
        || lower.contains("arriving")
        || lower.contains("arrived")
        || lower.contains("destination")
    {
        ManeuverType::Arrive
    } else if lower.contains("tajam kiri") || lower.contains("sharp left") {
        ManeuverType::SharpLeft
    } else if lower.contains("tajam kanan") || lower.contains("sharp right") {
        ManeuverType::SharpRight
    } else if lower.contains("serong kiri")
        || lower.contains("slight left")
        || lower.contains("keep left")
    {
        ManeuverType::SlightLeft
    } else if lower.contains("serong kanan")
        || lower.contains("slight right")
        || lower.contains("keep right")
    {
        ManeuverType::SlightRight
    } else if lower.contains("kiri") || lower.contains("turn left") || lower.contains("left onto") {
        ManeuverType::TurnLeft
    } else if lower.contains("kanan")
        || lower.contains("turn right")
        || lower.contains("right onto")
    {
        ManeuverType::TurnRight
    } else {
        ManeuverType::Straight
    };

    // Prefer Android 15/16 ProgressStyle exact distance when supplied.
    let dist_to_turn = input
        .distance_to_turn_m
        .filter(|&m| m >= 0)
        .map(f64::from)
        .or_else(|| extract_distance_meters(&input.title))
        .or_else(|| extract_distance_meters(&input.text))
        .unwrap_or(0.0);

    let total_distance = input
        .total_remaining_m
        .filter(|&m| m >= 0)
        .map(f64::from)
        .or_else(|| extract_parenthesized_distance(&combined))
        .unwrap_or(dist_to_turn);

    let eta_mins = extract_minutes(&combined).unwrap_or(0.0);
    let mut street = extract_street_name(&input.title, &input.text);
    if street.is_empty()
        && let Some(ref seg) = input.segment_name
        && !seg.trim().is_empty()
    {
        street = seg.trim().to_string();
    }
    let source = if input.app.to_lowercase().contains("waze") {
        "waze-bridge".to_string()
    } else {
        "gmaps-bridge".to_string()
    };

    let haptic = if dist_to_turn <= 60.0 {
        match maneuver {
            ManeuverType::TurnLeft | ManeuverType::SlightLeft | ManeuverType::SharpLeft => {
                HapticPattern::TurnLeft2x
            }
            ManeuverType::TurnRight | ManeuverType::SlightRight | ManeuverType::SharpRight => {
                HapticPattern::TurnRight1xLong
            }
            ManeuverType::Uturn | ManeuverType::Roundabout => HapticPattern::Uturn3x,
            ManeuverType::Arrive => HapticPattern::ArriveChime,
            _ => HapticPattern::None,
        }
    } else if dist_to_turn <= 150.0 {
        HapticPattern::Prep150m
    } else {
        HapticPattern::None
    };

    let audio_cue = if dist_to_turn > 120.0 && dist_to_turn <= 165.0 {
        AudioCue::Prep
    } else {
        match maneuver {
            ManeuverType::TurnLeft | ManeuverType::SharpLeft => AudioCue::Left,
            ManeuverType::TurnRight | ManeuverType::SharpRight => AudioCue::Right,
            ManeuverType::SlightLeft => AudioCue::SlightLeft,
            ManeuverType::SlightRight => AudioCue::SlightRight,
            ManeuverType::Uturn => AudioCue::Uturn,
            ManeuverType::Roundabout => AudioCue::Roundabout,
            ManeuverType::Arrive => AudioCue::Arrive,
            _ => AudioCue::None,
        }
    };

    NavPayload {
        active: true,
        source,
        maneuver,
        distance_to_turn: dist_to_turn,
        total_distance,
        eta_seconds: eta_mins * 60.0,
        next_street: truncate_chars(&street, 42),
        street_name: truncate_chars(&street, 42),
        instruction: indonesian_instruction(maneuver, &street),
        arrival_time: if eta_mins > 0.0 {
            format!("{} mnt", eta_mins.round() as u64)
        } else {
            String::new()
        },
        haptic,
        audio_cue,
        wake_hint: if dist_to_turn <= 150.0 {
            WakeHint::Boost2000nit
        } else {
            WakeHint::Normal
        },
        ..NavPayload::default()
    }
}

fn extract_distance_meters(s: &str) -> Option<f64> {
    let tokens: Vec<&str> = s.split_whitespace().collect();
    for pair in tokens.windows(2) {
        let num_str = pair[0]
            .trim_matches(|c: char| !c.is_ascii_digit() && c != ',' && c != '.')
            .replace(',', ".");
        let unit = pair[1]
            .trim_matches(|c: char| !c.is_ascii_alphabetic())
            .to_ascii_lowercase();
        if let Ok(val) = num_str.parse::<f64>() {
            if unit == "km" {
                return Some(val * 1000.0);
            }
            if unit == "m" || unit == "meter" {
                return Some(val);
            }
        }
    }
    None
}

fn extract_parenthesized_distance(s: &str) -> Option<f64> {
    let start = s.find('(')?;
    let rest = &s[start + 1..];
    let end = rest.find(')')?;
    extract_distance_meters(&rest[..end])
}

fn extract_minutes(s: &str) -> Option<f64> {
    let tokens: Vec<&str> = s.split_whitespace().collect();
    for pair in tokens.windows(2) {
        let num_str = pair[0].trim_matches(|c: char| !c.is_ascii_digit());
        let unit = pair[1]
            .trim_matches(|c: char| !c.is_ascii_alphabetic())
            .to_ascii_lowercase();
        if (unit == "mnt" || unit == "min" || unit == "menit")
            && let Ok(val) = num_str.parse::<f64>()
        {
            return Some(val);
        }
    }
    None
}

fn extract_street_name(title: &str, text: &str) -> String {
    if let Some((_, rhs)) = title.split_once('·') {
        let trimmed = rhs.trim();
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
    }
    for marker in [" ke ", " onto ", " toward "] {
        if let Some((_, rhs)) = text.split_once(marker) {
            let clean = rhs.split('•').next().unwrap_or(rhs).trim();
            if !clean.is_empty() {
                return clean.to_string();
            }
        }
    }
    truncate_chars(title.trim(), 40)
}

/// Parse OSM Overpass JSON response into Motor-Indonesia Hazard Radar badges.
pub fn parse_overpass_hazards(json_str: &str) -> Vec<HazardBadge> {
    #[derive(Deserialize)]
    struct OverpassResp {
        #[serde(default)]
        elements: Vec<OverpassElement>,
    }
    #[derive(Deserialize)]
    struct OverpassElement {
        lat: Option<f64>,
        lon: Option<f64>,
        tags: Option<serde_json::Value>,
    }

    let Ok(parsed) = serde_json::from_str::<OverpassResp>(json_str) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for el in parsed.elements {
        let (Some(lat), Some(lon), Some(tags)) = (el.lat, el.lon, el.tags) else {
            continue;
        };
        let kind_label = if tags.get("railway").and_then(|v| v.as_str()) == Some("level_crossing") {
            Some((HazardKind::RailCrossing, "Perlintasan Rel"))
        } else if tags.get("amenity").and_then(|v| v.as_str()) == Some("fuel") {
            Some((HazardKind::FuelStation, "SPBU"))
        } else if tags.get("highway").and_then(|v| v.as_str()) == Some("speed_camera") {
            Some((HazardKind::SpeedCamera, "Kamera Kecepatan"))
        } else {
            None
        };
        if let Some((kind, default_label)) = kind_label {
            let name = tags
                .get("name")
                .and_then(|v| v.as_str())
                .filter(|s| !s.trim().is_empty())
                .unwrap_or(default_label);
            out.push(HazardBadge {
                kind,
                label: truncate_chars(name, 26),
                distance_meters: 0.0,
                lat,
                lon,
            });
        }
    }
    out
}

/// Async routing client (Valhalla with `motor_scooter` no-tolls + OSRM fallback).
pub async fn compute_route(
    from: GeoPoint,
    to: GeoPoint,
    mode: VehicleMode,
) -> Result<ComputedRoute, String> {
    validate_coords(from.lat, from.lon)?;
    validate_coords(to.lat, to.lon)?;

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .user_agent(USER_AGENT)
        .build()
        .map_err(|e| format!("HTTP client init failed: {e}"))?;

    if let Ok(r) = route_valhalla(&client, from, to, mode).await {
        return Ok(r);
    }
    route_osrm(&client, from, to, mode).await
}

async fn route_valhalla(
    client: &reqwest::Client,
    from: GeoPoint,
    to: GeoPoint,
    mode: VehicleMode,
) -> Result<ComputedRoute, String> {
    let mut costing_options = serde_json::Map::new();
    if mode == VehicleMode::Motorcycle {
        costing_options.insert(
            "motor_scooter".to_string(),
            json!({ "use_tolls": 0.0, "use_highways": 0.1 }),
        );
    }
    let body = json!({
        "locations": [
            { "lat": from.lat, "lon": from.lon },
            { "lat": to.lat, "lon": to.lon }
        ],
        "costing": mode.valhalla_costing(),
        "costing_options": costing_options,
        "directions_options": { "units": "kilometers", "language": "id-ID" }
    });

    let resp = client
        .post("https://valhalla1.openstreetmap.de/route")
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("Valhalla request error: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("Valhalla HTTP {}", resp.status()));
    }
    let val: serde_json::Value = resp
        .json()
        .await
        .map_err(|e| format!("Valhalla decode error: {e}"))?;

    let leg = val
        .pointer("/trip/legs/0")
        .ok_or_else(|| "Valhalla missing trip leg".to_string())?;
    let shape = leg
        .get("shape")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "Valhalla missing polyline shape".to_string())?;
    let decoded =
        polyline::decode_polyline(shape, 6).map_err(|e| format!("polyline6 decode error: {e}"))?;
    let points: Vec<GeoPoint> = decoded
        .into_iter()
        .map(|c| GeoPoint { lat: c.y, lon: c.x })
        .collect();

    let mut steps = Vec::new();
    if let Some(arr) = leg.get("maneuvers").and_then(|v| v.as_array()) {
        for m in arr {
            let idx = m
                .get("begin_shape_index")
                .and_then(|v| v.as_u64())
                .unwrap_or(0) as usize;
            let ty = m.get("type").and_then(|v| v.as_u64()).unwrap_or(0);
            let street = m
                .get("street_names")
                .and_then(|v| v.as_array())
                .and_then(|a| a.first())
                .and_then(|s| s.as_str())
                .unwrap_or("");
            steps.push(RouteStepMeta {
                index: idx,
                maneuver: map_valhalla_maneuver(ty),
                street: truncate_chars(street, 40),
                speed_limit_kmh: 50,
            });
        }
    }

    let total_km = val
        .pointer("/trip/summary/length")
        .and_then(|v| v.as_f64())
        .unwrap_or(0.0);
    let total_s = val
        .pointer("/trip/summary/time")
        .and_then(|v| v.as_f64())
        .unwrap_or(0.0);

    Ok(ComputedRoute {
        engine: "valhalla".to_string(),
        mode,
        points,
        steps,
        total_distance_m: total_km * 1000.0,
        total_duration_s: total_s,
        hazards: Vec::new(),
    })
}

async fn route_osrm(
    client: &reqwest::Client,
    from: GeoPoint,
    to: GeoPoint,
    mode: VehicleMode,
) -> Result<ComputedRoute, String> {
    let url = format!(
        "https://router.project-osrm.org/route/v1/{}/{},{};{},{}?overview=full&geometries=polyline6&steps=true",
        mode.osrm_profile(),
        from.lon,
        from.lat,
        to.lon,
        to.lat
    );
    let resp = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("OSRM request error: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("OSRM HTTP {}", resp.status()));
    }
    let val: serde_json::Value = resp
        .json()
        .await
        .map_err(|e| format!("OSRM decode error: {e}"))?;
    let route = val
        .pointer("/routes/0")
        .ok_or_else(|| "OSRM returned no routes".to_string())?;
    let shape = route
        .get("geometry")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "OSRM missing geometry".to_string())?;
    let decoded = polyline::decode_polyline(shape, 6)
        .map_err(|e| format!("OSRM polyline6 decode error: {e}"))?;
    let points: Vec<GeoPoint> = decoded
        .into_iter()
        .map(|c| GeoPoint { lat: c.y, lon: c.x })
        .collect();
    let steps = derive_steps_from_polyline(&points, "Rute OSRM");
    let total_distance_m = route
        .get("distance")
        .and_then(|v| v.as_f64())
        .unwrap_or(0.0);
    let total_duration_s = route
        .get("duration")
        .and_then(|v| v.as_f64())
        .unwrap_or(0.0);

    Ok(ComputedRoute {
        engine: "osrm".to_string(),
        mode,
        points,
        steps,
        total_distance_m,
        total_duration_s,
        hazards: Vec::new(),
    })
}

fn map_valhalla_maneuver(code: u64) -> ManeuverType {
    match code {
        4..=6 => ManeuverType::Arrive,
        9 | 18 | 20 | 23 => ManeuverType::SlightRight,
        10 => ManeuverType::TurnRight,
        11 => ManeuverType::SharpRight,
        12 | 13 => ManeuverType::Uturn,
        14 => ManeuverType::SharpLeft,
        15 => ManeuverType::TurnLeft,
        16 | 19 | 21 | 24 => ManeuverType::SlightLeft,
        26 | 27 => ManeuverType::Roundabout,
        _ => ManeuverType::Straight,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_gpx_with_unicode_name() {
        let gpx = r#"<?xml version="1.0"?><gpx><trk><name>Jl. Sudirman 🚉</name><trkseg>
            <trkpt lat="-6.2088" lon="106.8206"/>
            <trkpt lat="-6.2000" lon="106.8250"/>
        </trkseg></trk></gpx>"#;
        let (name, pts) = parse_gpx(gpx).expect("parse gpx");
        assert!(name.contains("🚉"));
        assert_eq!(pts.len(), 2);
    }

    #[test]
    fn parse_gmaps_indonesian_right_turn() {
        let input = GmapsNotificationInput {
            title: "200 m · Jl. Gatot Subroto".to_string(),
            text: "Belok kanan ke Jl. Gatot Subroto • 12 mnt (4,5 km)".to_string(),
            subtext: String::new(),
            app: "com.google.android.apps.maps".to_string(),
            distance_to_turn_m: None,
            total_remaining_m: None,
            segment_name: None,
        };
        let p = parse_gmaps_notification(&input);
        assert_eq!(p.maneuver, ManeuverType::TurnRight);
        assert!((p.distance_to_turn - 200.0).abs() < 0.1);
        assert!((p.total_distance - 4500.0).abs() < 0.1);
        assert!((p.eta_seconds - 720.0).abs() < 0.1);
        assert_eq!(p.source, "gmaps-bridge");
    }

    #[test]
    fn gmaps_progress_style_and_anti_jitter_filter() {
        let mut filter = GmapsFilterState::default();

        // 1. Fake "Arriving" at route start (2500m left) must be rejected.
        let fake_arrive = GmapsNotificationInput {
            title: "Arriving at Monas".to_string(),
            text: String::new(),
            subtext: "Arrive 18:00".to_string(),
            app: "com.google.android.apps.maps".to_string(),
            distance_to_turn_m: Some(10),
            total_remaining_m: Some(2500),
            segment_name: Some("Jl. Medan Merdeka".to_string()),
        };
        assert!(!filter.accept(&fake_arrive, &parse_gmaps_notification(&fake_arrive)));

        // 2. Android 15/16 ProgressStyle exact distance when EXTRA_TEXT is empty.
        let valid_turn = GmapsNotificationInput {
            title: "Belok kiri ke Jl. Thamrin".to_string(),
            text: String::new(),
            subtext: "12 mnt".to_string(),
            app: "com.google.android.apps.maps".to_string(),
            distance_to_turn_m: Some(420),
            total_remaining_m: Some(3200),
            segment_name: Some("Jl. Thamrin".to_string()),
        };
        let parsed = parse_gmaps_notification(&valid_turn);
        assert!((parsed.distance_to_turn - 420.0).abs() < 0.1);
        assert!((parsed.total_distance - 3200.0).abs() < 0.1);
        assert!(filter.accept(&valid_turn, &parsed));

        // 3. Sudden glitch jump 420m -> 15m on same instruction must be rejected.
        let jitter = GmapsNotificationInput {
            distance_to_turn_m: Some(15),
            ..valid_turn
        };
        assert!(!filter.accept(&jitter, &parse_gmaps_notification(&jitter)));
    }

    #[test]
    fn route_pack_stays_under_8kb() {
        let pts: Vec<GeoPoint> = (0..120)
            .map(|i| GeoPoint {
                lat: -6.20 + f64::from(i) * 0.0005,
                lon: 106.82 + (f64::from(i) * 0.1).sin() * 0.002,
            })
            .collect();
        let steps = derive_steps_from_polyline(&pts, "Jl. Protokol");
        let pack = build_route_pack(1, VehicleMode::Motorcycle, &pts, &steps, &[], 8192)
            .expect("route pack");
        let bytes = serde_json::to_vec(&pack).expect("json");
        assert!(
            bytes.len() <= 8192,
            "route pack too large: {}B",
            bytes.len()
        );
    }
}
