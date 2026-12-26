use std::f64::consts::PI;

use rstar::{AABB, RTree, RTreeObject};

use crate::protocol::{
    AudioCue, GeoPoint, HapticPattern, HazardBadge, ManeuverType, NavPayload, VehicleMode, WakeHint,
};

const EARTH_RADIUS_M: f64 = 6_371_000.0;

/// UTF-8 safe string truncation by Unicode scalar values (never slices mid-character).
pub fn truncate_chars(s: &str, max_chars: usize) -> String {
    if max_chars == 0 {
        return String::new();
    }
    let mut chars = s.chars();
    let mut out: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() && max_chars > 1 {
        out.pop();
        out.push('…');
    }
    out
}

/// Validate geographic coordinate bounds.
pub fn validate_coords(lat: f64, lon: f64) -> Result<(), String> {
    if !lat.is_finite() || !(-90.0..=90.0).contains(&lat) {
        return Err(format!("latitude {lat} must be within [-90, 90]"));
    }
    if !lon.is_finite() || !(-180.0..=180.0).contains(&lon) {
        return Err(format!("longitude {lon} must be within [-180, 180]"));
    }
    Ok(())
}

/// Validate map zoom level supported by Bip 6.
pub fn validate_zoom(zoom: u8) -> Result<(), String> {
    if !(14..=18).contains(&zoom) {
        return Err(format!("zoom {zoom} must be within [14, 18]"));
    }
    Ok(())
}

/// Haversine distance in meters between two WGS-84 coordinates.
pub fn haversine_m(a: GeoPoint, b: GeoPoint) -> f64 {
    let lat1 = a.lat.to_radians();
    let lat2 = b.lat.to_radians();
    let dlat = (b.lat - a.lat).to_radians();
    let dlon = (b.lon - a.lon).to_radians();
    let s = (dlat * 0.5).sin().powi(2) + lat1.cos() * lat2.cos() * (dlon * 0.5).sin().powi(2);
    2.0 * EARTH_RADIUS_M * s.clamp(0.0, 1.0).sqrt().asin()
}

/// Forward azimuth bearing in degrees `[0, 360)`.
pub fn bearing_deg(from: GeoPoint, to: GeoPoint) -> f64 {
    let lat1 = from.lat.to_radians();
    let lat2 = to.lat.to_radians();
    let dlon = (to.lon - from.lon).to_radians();
    let y = dlon.sin() * lat2.cos();
    let x = lat1.cos() * lat2.sin() - lat1.sin() * lat2.cos() * dlon.cos();
    (y.atan2(x).to_degrees() + 360.0) % 360.0
}

/// Smallest signed angle difference between two bearings in degrees `[-180, 180]`.
pub fn angle_diff_deg(a: f64, b: f64) -> f64 {
    let d = (b - a + 540.0) % 360.0 - 180.0;
    if d < -180.0 { d + 360.0 } else { d }
}

/// Circular Kalman/low-pass heading filter with speed-dependent orientation lock.
#[derive(Debug, Clone)]
pub struct HeadingFilter {
    current_deg: f64,
    variance: f64,
    initialized: bool,
}

impl Default for HeadingFilter {
    fn default() -> Self {
        Self {
            current_deg: 0.0,
            variance: 1.0,
            initialized: false,
        }
    }
}

impl HeadingFilter {
    /// Update heading estimate and return `(smoothed_heading_deg, locked_flag)`.
    pub fn update(&mut self, raw_deg: f64, speed_kmh: f64, mode: VehicleMode) -> (f64, bool) {
        let norm_raw = ((raw_deg % 360.0) + 360.0) % 360.0;
        if !self.initialized {
            self.current_deg = norm_raw;
            self.initialized = true;
            return (self.current_deg, speed_kmh < mode.heading_lock_kmh());
        }

        // Lock orientation when stationary or creeping below threshold.
        if speed_kmh < mode.heading_lock_kmh() {
            return (self.current_deg, true);
        }

        // 1D circular Kalman update on shortest angular delta.
        let process_noise = 0.08;
        let measurement_noise = if speed_kmh > 25.0 { 0.12 } else { 0.28 };
        self.variance += process_noise;
        let gain = self.variance / (self.variance + measurement_noise);
        let delta = angle_diff_deg(self.current_deg, norm_raw);
        self.current_deg = ((self.current_deg + gain * delta) % 360.0 + 360.0) % 360.0;
        self.variance *= 1.0 - gain;

        (self.current_deg, false)
    }

    pub fn current(&self) -> f64 {
        self.current_deg
    }
}

/// Indexed route segment for R-Tree `O(log N)` road-snapping.
#[derive(Debug, Clone)]
pub struct RouteSegment {
    pub index: usize,
    pub start: GeoPoint,
    pub end: GeoPoint,
    bbox: AABB<[f64; 2]>,
}

impl RTreeObject for RouteSegment {
    type Envelope = AABB<[f64; 2]>;

    fn envelope(&self) -> Self::Envelope {
        self.bbox
    }
}

#[derive(Debug, Clone)]
pub struct SnapResult {
    pub segment_index: usize,
    pub snapped_point: GeoPoint,
    pub distance_meters: f64,
    pub segment_bearing_deg: f64,
}

#[derive(Debug, Clone)]
pub struct RouteIndex {
    points: Vec<GeoPoint>,
    cumulative_m: Vec<f64>,
    tree: RTree<RouteSegment>,
}

impl RouteIndex {
    pub fn build(points: Vec<GeoPoint>) -> Self {
        let mut cumulative_m = Vec::with_capacity(points.len());
        let mut acc = 0.0;
        for (i, pt) in points.iter().enumerate() {
            if i > 0 {
                acc += haversine_m(points[i - 1], *pt);
            }
            cumulative_m.push(acc);
        }

        let segments: Vec<RouteSegment> = points
            .windows(2)
            .enumerate()
            .map(|(i, w)| {
                let start = w[0];
                let end = w[1];
                let min_x = start.lon.min(end.lon);
                let max_x = start.lon.max(end.lon);
                let min_y = start.lat.min(end.lat);
                let max_y = start.lat.max(end.lat);
                RouteSegment {
                    index: i,
                    start,
                    end,
                    bbox: AABB::from_corners([min_x, min_y], [max_x, max_y]),
                }
            })
            .collect();

        let tree = RTree::bulk_load(segments);
        Self {
            points,
            cumulative_m,
            tree,
        }
    }

    pub fn points(&self) -> &[GeoPoint] {
        &self.points
    }

    pub fn total_distance_m(&self) -> f64 {
        self.cumulative_m.last().copied().unwrap_or(0.0)
    }

    pub fn distance_at_index(&self, idx: usize) -> f64 {
        if self.cumulative_m.is_empty() {
            return 0.0;
        }
        self.cumulative_m[idx.min(self.cumulative_m.len() - 1)]
    }

    /// Snap a GPS position to the closest route segment via R-Tree candidate search.
    pub fn snap(&self, pos: GeoPoint) -> Option<SnapResult> {
        if self.points.is_empty() {
            return None;
        }
        if self.points.len() == 1 {
            let p = self.points[0];
            return Some(SnapResult {
                segment_index: 0,
                snapped_point: p,
                distance_meters: haversine_m(pos, p),
                segment_bearing_deg: 0.0,
            });
        }

        let cos_lat = pos.lat.to_radians().cos().max(0.01);
        let m_per_deg_lat = 111_320.0;
        let m_per_deg_lon = 111_320.0 * cos_lat;

        // Expand envelope ~350m around position for fast candidate lookup; fallback to full scan if far.
        let dlat = 350.0 / m_per_deg_lat;
        let dlon = 350.0 / m_per_deg_lon;
        let query = AABB::from_corners(
            [pos.lon - dlon, pos.lat - dlat],
            [pos.lon + dlon, pos.lat + dlat],
        );

        let candidates: Vec<&RouteSegment> =
            self.tree.locate_in_envelope_intersecting(&query).collect();
        let iter: Box<dyn Iterator<Item = &RouteSegment>> = if candidates.is_empty() {
            Box::new(self.tree.iter())
        } else {
            Box::new(candidates.into_iter())
        };

        let mut best: Option<SnapResult> = None;
        for seg in iter {
            let ax = (seg.start.lon - pos.lon) * m_per_deg_lon;
            let ay = (seg.start.lat - pos.lat) * m_per_deg_lat;
            let bx = (seg.end.lon - pos.lon) * m_per_deg_lon;
            let by = (seg.end.lat - pos.lat) * m_per_deg_lat;
            let dx = bx - ax;
            let dy = by - ay;
            let len_sq = dx * dx + dy * dy;
            let t = if len_sq > 1e-6 {
                ((-ax * dx - ay * dy) / len_sq).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let snapped = GeoPoint {
                lat: seg.start.lat + (seg.end.lat - seg.start.lat) * t,
                lon: seg.start.lon + (seg.end.lon - seg.start.lon) * t,
            };
            let dist = haversine_m(pos, snapped);
            if best.as_ref().is_none_or(|b| dist < b.distance_meters) {
                best = Some(SnapResult {
                    segment_index: seg.index,
                    snapped_point: snapped,
                    distance_meters: dist,
                    segment_bearing_deg: bearing_deg(seg.start, seg.end),
                });
            }
        }
        best
    }

    /// Project nearby forward route points into heading-up screen-relative pixels `[dx, dy]`.
    pub fn project_relative_px(
        &self,
        pos: GeoPoint,
        heading_deg: f64,
        start_idx: usize,
        radius_m: f64,
        px_per_m: f64,
        max_pts: usize,
    ) -> Vec<[i32; 2]> {
        let mut out = Vec::new();
        if self.points.is_empty() {
            return out;
        }
        let rad = heading_deg.to_radians();
        let cos_h = rad.cos();
        let sin_h = rad.sin();
        let m_lat = 111_320.0;
        let m_lon = 111_320.0 * pos.lat.to_radians().cos().max(0.01);

        let mut acc = 0.0;
        let idx0 = start_idx.min(self.points.len() - 1);
        let mut prev = self.points[idx0];
        let mut last_pt: Option<[i32; 2]> = None;

        for (offset, pt) in self.points[idx0..].iter().enumerate() {
            if offset > 0 {
                acc += haversine_m(prev, *pt);
                prev = *pt;
            }
            let east = (pt.lon - pos.lon) * m_lon;
            let north = (pt.lat - pos.lat) * m_lat;
            let rx = east * cos_h - north * sin_h;
            let ry = east * sin_h + north * cos_h;
            let px = (rx * px_per_m).round().clamp(-180.0, 180.0) as i32;
            let py = (-ry * px_per_m).round().clamp(-140.0, 100.0) as i32;
            let cur = [px, py];

            let moved = last_pt.is_none_or(|p| (p[0] - cur[0]).abs() + (p[1] - cur[1]).abs() >= 6);
            if moved || offset == 0 || idx0 + offset == self.points.len() - 1 {
                out.push(cur);
                last_pt = Some(cur);
            }
            if out.len() >= max_pts || (acc > radius_m && out.len() >= 2) {
                break;
            }
        }
        out
    }
}

/// Infer maneuver type from turn angle change in degrees `[-180, 180]`.
pub fn maneuver_from_angle(delta_deg: f64) -> ManeuverType {
    let abs_d = delta_deg.abs();
    if abs_d < 22.0 {
        ManeuverType::Straight
    } else if abs_d < 55.0 {
        if delta_deg < 0.0 {
            ManeuverType::SlightLeft
        } else {
            ManeuverType::SlightRight
        }
    } else if abs_d < 120.0 {
        if delta_deg < 0.0 {
            ManeuverType::TurnLeft
        } else {
            ManeuverType::TurnRight
        }
    } else if abs_d < 155.0 {
        if delta_deg < 0.0 {
            ManeuverType::SharpLeft
        } else {
            ManeuverType::SharpRight
        }
    } else {
        ManeuverType::Uturn
    }
}

/// Build Indonesian turn instruction string.
pub fn indonesian_instruction(maneuver: ManeuverType, street: &str) -> String {
    let action = match maneuver {
        ManeuverType::Idle => "Siap navigasi",
        ManeuverType::Straight => "Lurus terus",
        ManeuverType::TurnLeft => "Belok kiri",
        ManeuverType::TurnRight => "Belok kanan",
        ManeuverType::SlightLeft => "Serong kiri",
        ManeuverType::SlightRight => "Serong kanan",
        ManeuverType::SharpLeft => "Belok tajam kiri",
        ManeuverType::SharpRight => "Belok tajam kanan",
        ManeuverType::Uturn => "Putar balik",
        ManeuverType::Roundabout => "Masuk bundaran",
        ManeuverType::Arrive => "Tiba di tujuan",
    };
    let clean = truncate_chars(street.trim(), 40);
    if !clean.is_empty() && !matches!(maneuver, ManeuverType::Arrive | ManeuverType::Idle) {
        format!("{action} ke {clean}")
    } else {
        action.to_string()
    }
}

/// Map maneuver + alerts into Haptic Morse pattern for Amazfit Bip 6.
pub fn compute_haptic(
    maneuver: ManeuverType,
    dist_to_turn: f64,
    overspeed: bool,
    has_close_hazard: bool,
) -> HapticPattern {
    if overspeed {
        return HapticPattern::OverspeedPulse;
    }
    if has_close_hazard {
        return HapticPattern::HazardWarn;
    }
    if maneuver == ManeuverType::Arrive && dist_to_turn <= 35.0 {
        return HapticPattern::ArriveChime;
    }
    if dist_to_turn <= 60.0 {
        return match maneuver {
            ManeuverType::TurnLeft | ManeuverType::SlightLeft | ManeuverType::SharpLeft => {
                HapticPattern::TurnLeft2x
            }
            ManeuverType::TurnRight | ManeuverType::SlightRight | ManeuverType::SharpRight => {
                HapticPattern::TurnRight1xLong
            }
            ManeuverType::Uturn | ManeuverType::Roundabout => HapticPattern::Uturn3x,
            _ => HapticPattern::None,
        };
    }
    if dist_to_turn <= 150.0 && maneuver != ManeuverType::Straight && maneuver != ManeuverType::Idle
    {
        HapticPattern::Prep150m
    } else {
        HapticPattern::None
    }
}

/// Map navigation state to speaker audio cue on Bip 6 (`@zos/media`).
pub fn compute_audio_cue(
    maneuver: ManeuverType,
    dist_to_turn: f64,
    overspeed: bool,
    off_route: bool,
    has_close_hazard: bool,
) -> AudioCue {
    if overspeed {
        return AudioCue::Overspeed;
    }
    if off_route {
        return AudioCue::Reroute;
    }
    if has_close_hazard {
        return AudioCue::Hazard;
    }
    if maneuver == ManeuverType::Arrive && dist_to_turn <= 40.0 {
        return AudioCue::Arrive;
    }
    if dist_to_turn <= 120.0 {
        return match maneuver {
            ManeuverType::TurnLeft | ManeuverType::SharpLeft => AudioCue::Left,
            ManeuverType::TurnRight | ManeuverType::SharpRight => AudioCue::Right,
            ManeuverType::SlightLeft => AudioCue::SlightLeft,
            ManeuverType::SlightRight => AudioCue::SlightRight,
            ManeuverType::Uturn => AudioCue::Uturn,
            ManeuverType::Roundabout => AudioCue::Roundabout,
            _ => AudioCue::None,
        };
    }
    if dist_to_turn <= 165.0 && !matches!(maneuver, ManeuverType::Straight | ManeuverType::Idle) {
        return AudioCue::Prep;
    }
    AudioCue::None
}

/// Smart Wake-on-Turn brightness policy for Bip 6 2000-nit AMOLED.
pub fn compute_wake_hint(
    active: bool,
    dist_to_turn: f64,
    overspeed: bool,
    off_route: bool,
    has_close_hazard: bool,
) -> WakeHint {
    if !active {
        return WakeHint::Normal;
    }
    if overspeed || off_route || has_close_hazard || dist_to_turn <= 150.0 {
        WakeHint::Boost2000nit
    } else if dist_to_turn > 500.0 {
        WakeHint::Dim
    } else {
        WakeHint::Normal
    }
}

/// Navigation state machine with off-route hysteresis (`> 45m` for `>= 3` consecutive fixes).
#[derive(Debug, Clone, Default)]
pub struct NavFsm {
    off_route_ticks: u32,
    heading_filter: HeadingFilter,
    pub speed_limit_override: Option<u16>,
}

#[derive(Debug, Clone)]
pub struct RouteStepMeta {
    pub index: usize,
    pub maneuver: ManeuverType,
    pub street: String,
    pub speed_limit_kmh: u16,
}

impl NavFsm {
    pub fn reset(&mut self) {
        self.off_route_ticks = 0;
    }

    #[allow(clippy::too_many_arguments)]
    pub fn update_nav(
        &mut self,
        payload: &mut NavPayload,
        pos: GeoPoint,
        raw_heading: f64,
        speed_kmh: f64,
        route: &RouteIndex,
        steps: &[RouteStepMeta],
        hazards: &[HazardBadge],
    ) {
        let (heading, locked) = self
            .heading_filter
            .update(raw_heading, speed_kmh, payload.vehicle);
        payload.lat = pos.lat;
        payload.lon = pos.lon;
        payload.speed_kmh = speed_kmh.max(0.0);
        payload.heading = heading;
        payload.heading_locked = locked;

        let Some(snap) = route.snap(pos) else {
            payload.active = false;
            return;
        };

        payload.active = true;
        payload.source = "rust-osm".to_string();

        if snap.distance_meters > 45.0 {
            self.off_route_ticks = self.off_route_ticks.saturating_add(1);
        } else {
            self.off_route_ticks = 0;
        }
        payload.off_route = self.off_route_ticks >= 3;
        payload.reroute_requested = payload.off_route;

        let traveled = route.distance_at_index(snap.segment_index);
        let remaining = (route.total_distance_m() - traveled).max(0.0);
        payload.total_distance = remaining;

        let avg_mps = match payload.vehicle {
            VehicleMode::Walk => 1.35,
            VehicleMode::Bus => 7.5,
            VehicleMode::Motorcycle => 10.5,
            VehicleMode::Car => 11.5,
        };
        let eff_mps = if speed_kmh > 5.0 {
            (speed_kmh / 3.6) * 0.4 + avg_mps * 0.6
        } else {
            avg_mps
        };
        payload.eta_seconds = remaining / eff_mps.max(0.5);

        // Locate next maneuver step strictly ahead of current segment index.
        let next_step = steps
            .iter()
            .find(|s| s.index > snap.segment_index)
            .or_else(|| steps.last());
        let cur_step = steps
            .iter()
            .rev()
            .find(|s| s.index <= snap.segment_index)
            .or_else(|| steps.first());

        if let Some(ns) = next_step {
            let d_turn = (route.distance_at_index(ns.index) - traveled).max(0.0);
            payload.maneuver = ns.maneuver;
            payload.distance_to_turn = d_turn;
            payload.next_street = truncate_chars(&ns.street, 42);
            payload.instruction = indonesian_instruction(ns.maneuver, &ns.street);
        } else {
            payload.maneuver = if remaining <= 30.0 {
                ManeuverType::Arrive
            } else {
                ManeuverType::Straight
            };
            payload.distance_to_turn = remaining;
            payload.instruction = indonesian_instruction(payload.maneuver, &payload.next_street);
        }

        if let Some(cs) = cur_step {
            payload.street_name = truncate_chars(&cs.street, 42);
            payload.speed_limit = self.speed_limit_override.unwrap_or(cs.speed_limit_kmh);
        } else if let Some(ov) = self.speed_limit_override {
            payload.speed_limit = ov;
        }

        payload.overspeed =
            payload.speed_limit > 0 && payload.speed_kmh > f64::from(payload.speed_limit) + 2.0;

        // Filter nearby hazards within 400m.
        let mut nearby: Vec<HazardBadge> = hazards
            .iter()
            .map(|h| {
                let mut cloned = h.clone();
                cloned.distance_meters = haversine_m(
                    pos,
                    GeoPoint {
                        lat: h.lat,
                        lon: h.lon,
                    },
                );
                cloned
            })
            .filter(|h| h.distance_meters <= 400.0)
            .collect();
        nearby.sort_by(|a, b| a.distance_meters.total_cmp(&b.distance_meters));
        nearby.truncate(3);
        let has_close_hazard = nearby.iter().any(|h| h.distance_meters <= 180.0);
        payload.hazards = nearby;

        payload.haptic = compute_haptic(
            payload.maneuver,
            payload.distance_to_turn,
            payload.overspeed,
            has_close_hazard,
        );
        payload.audio_cue = compute_audio_cue(
            payload.maneuver,
            payload.distance_to_turn,
            payload.overspeed,
            payload.off_route,
            has_close_hazard,
        );
        payload.wake_hint = compute_wake_hint(
            payload.active,
            payload.distance_to_turn,
            payload.overspeed,
            payload.off_route,
            has_close_hazard,
        );
        payload.route_points =
            route.project_relative_px(pos, heading, snap.segment_index, 300.0, 0.48, 20);
        payload.arrival_time = format_duration_short(payload.eta_seconds);
    }
}

pub fn format_duration_short(secs: f64) -> String {
    let mins = (secs / 60.0).ceil().max(1.0) as u64;
    if mins >= 60 {
        format!("{}j {}m", mins / 60, mins % 60)
    } else {
        format!("{mins} mnt")
    }
}

/// Douglas-Peucker polyline simplification (tolerance in meters).
pub fn simplify_douglas_peucker(pts: &[GeoPoint], tolerance_m: f64) -> Vec<GeoPoint> {
    if pts.len() <= 2 {
        return pts.to_vec();
    }
    let first = pts[0];
    let last = pts[pts.len() - 1];
    let cos_lat = first.lat.to_radians().cos().max(0.01);
    let m_lat = 111_320.0;
    let m_lon = 111_320.0 * cos_lat;

    let ax = (last.lon - first.lon) * m_lon;
    let ay = (last.lat - first.lat) * m_lat;
    let ab_len_sq = ax * ax + ay * ay;

    let mut max_d = -1.0_f64;
    let mut split_idx = 0usize;

    for (i, p) in pts.iter().enumerate().take(pts.len() - 1).skip(1) {
        let px = (p.lon - first.lon) * m_lon;
        let py = (p.lat - first.lat) * m_lat;
        let d = if ab_len_sq > 1e-6 {
            let t = ((px * ax + py * ay) / ab_len_sq).clamp(0.0, 1.0);
            let dx = px - t * ax;
            let dy = py - t * ay;
            (dx * dx + dy * dy).sqrt()
        } else {
            (px * px + py * py).sqrt()
        };
        if d > max_d {
            max_d = d;
            split_idx = i;
        }
    }

    if max_d > tolerance_m && split_idx > 0 {
        let mut left = simplify_douglas_peucker(&pts[..=split_idx], tolerance_m);
        let right = simplify_douglas_peucker(&pts[split_idx..], tolerance_m);
        left.pop();
        left.extend(right);
        left
    } else {
        vec![first, last]
    }
}

/// Convert WGS-84 `(lat, lon)` to Web Mercator world pixel coordinates (`256 * 2^zoom`).
pub fn lat_lon_to_world_px(lat: f64, lon: f64, zoom: u8) -> (f64, f64) {
    let n = f64::from(1u32 << zoom);
    let tile_size = 256.0;
    let x = (lon + 180.0) / 360.0 * n * tile_size;
    let lat_rad = lat.clamp(-85.0511, 85.0511).to_radians();
    let y = (1.0 - (lat_rad.tan() + 1.0 / lat_rad.cos()).ln() / PI) / 2.0 * n * tile_size;
    (x, y)
}

pub fn lat_lon_to_tile(lat: f64, lon: f64, zoom: u8) -> (u32, u32) {
    let max_idx = (1u32 << zoom) - 1;
    let (wx, wy) = lat_lon_to_world_px(lat, lon, zoom);
    let tx = (wx / 256.0).floor().clamp(0.0, f64::from(max_idx)) as u32;
    let ty = (wy / 256.0).floor().clamp(0.0, f64::from(max_idx)) as u32;
    (tx, ty)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn truncate_chars_handles_unicode_safely() {
        let s = "Jl. Jend. Sudirman — Stasiun 🚉";
        let t = truncate_chars(s, 15);
        assert!(t.ends_with('…'));
        assert!(t.chars().count() <= 15);
        assert_eq!(truncate_chars("Pendek", 20), "Pendek");
    }

    #[test]
    fn heading_filter_locks_when_stationary() {
        let mut f = HeadingFilter::default();
        let (h0, locked0) = f.update(90.0, 40.0, VehicleMode::Motorcycle);
        assert!(!locked0);
        assert!((h0 - 90.0).abs() < 0.01);

        let (h1, locked1) = f.update(250.0, 0.5, VehicleMode::Motorcycle);
        assert!(locked1);
        assert!((h1 - 90.0).abs() < 0.01);
    }

    #[test]
    fn off_route_hysteresis_requires_three_ticks() {
        let route = RouteIndex::build(vec![
            GeoPoint {
                lat: -6.2000,
                lon: 106.8200,
            },
            GeoPoint {
                lat: -6.2050,
                lon: 106.8200,
            },
        ]);
        let mut fsm = NavFsm::default();
        let mut payload = NavPayload::default();
        let far = GeoPoint {
            lat: -6.2025,
            lon: 106.8250,
        };

        fsm.update_nav(&mut payload, far, 0.0, 30.0, &route, &[], &[]);
        assert!(!payload.off_route);
        fsm.update_nav(&mut payload, far, 0.0, 30.0, &route, &[], &[]);
        assert!(!payload.off_route);
        fsm.update_nav(&mut payload, far, 0.0, 30.0, &route, &[], &[]);
        assert!(payload.off_route);
        assert!(payload.reroute_requested);
    }

    #[test]
    fn haptic_and_wake_boost_near_turn() {
        assert_eq!(
            compute_haptic(ManeuverType::TurnLeft, 40.0, false, false),
            HapticPattern::TurnLeft2x
        );
        assert_eq!(
            compute_haptic(ManeuverType::TurnRight, 40.0, false, false),
            HapticPattern::TurnRight1xLong
        );
        assert_eq!(
            compute_wake_hint(true, 600.0, false, false, false),
            WakeHint::Dim
        );
        assert_eq!(
            compute_wake_hint(true, 100.0, false, false, false),
            WakeHint::Boost2000nit
        );
    }
}
