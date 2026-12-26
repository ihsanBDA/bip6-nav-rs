# Graph Report - bip6-nav-rs  (2026-12-26)

## Corpus Check
- 24 files · ~21,267 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 558 nodes · 1089 edges · 23 communities (20 shown, 3 thin omitted)
- Extraction: 94% EXTRACTED · 6% INFERRED · 0% AMBIGUOUS · INFERRED: 60 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- Axum Local HTTP Server
- Android Cockpit & ProgressStyle Bridge
- Protocol & CLI Core 3
- AMOLED 8-Bit Map Renderer
- GitHub Actions CI/CD
- Bip 6 Cockpit, Voice & Failover
- Protocol & CLI Core 7
- R-Tree & Kalman Spatial FSM
- Protocol & CLI Core 9
- GitHub Actions CI/CD
- GitHub Actions CI/CD
- SQLite MBTiles Storage
- Protocol & CLI Core 13
- Android JNI Rust Bridge
- Router, Search & G-Maps Anti-Jitter
- Protocol & CLI Core 16
- Astryx Control Dashboard
- Bip 6 Cockpit, Voice & Failover
- Android Cockpit & ProgressStyle Bridge
- Android Cockpit & ProgressStyle Bridge
- Router, Search & G-Maps Anti-Jitter
- Bip 6 Cockpit, Voice & Failover

## God Nodes (most connected - your core abstractions)
1. `GeoPoint` - 30 edges
2. `ManeuverType` - 24 edges
3. `VehicleMode` - 23 edges
4. `render_map_png()` - 21 edges
5. `run_cli()` - 18 edges
6. `AudioCue` - 18 edges
7. `SharedState` - 18 edges
8. `parse_gmaps_notification()` - 17 edges
9. `build_route_pack()` - 16 edges
10. `NavForegroundService` - 16 edges

## Surprising Connections (you probably didn't know these)
- `run_cli()` --calls--> `export_typescript_definitions()`  [INFERRED]
  bip6-nav-core/src/main.rs → bip6-nav-core/src/protocol.rs
- `run_cli()` --calls--> `fetch_tile_online()`  [INFERRED]
  bip6-nav-core/src/main.rs → bip6-nav-core/src/renderer.rs
- `run_cli()` --calls--> `render_map_png()`  [INFERRED]
  bip6-nav-core/src/main.rs → bip6-nav-core/src/renderer.rs
- `run_cli()` --calls--> `build_route_pack()`  [INFERRED]
  bip6-nav-core/src/main.rs → bip6-nav-core/src/router.rs
- `run_cli()` --calls--> `compute_route()`  [INFERRED]
  bip6-nav-core/src/main.rs → bip6-nav-core/src/router.rs

## Import Cycles
- None detected.

## Communities (23 total, 3 thin omitted)

### Community 0 - "Axum Local HTTP Server"
Cohesion: 0.09
Nodes (31): fetch_tile_online(), BakeReq, build_router(), GpsUpdateReq, GpxUploadReq, handle_get_map(), handle_get_nav(), handle_get_route_pack() (+23 more)

### Community 1 - "Android Cockpit & ProgressStyle Bridge"
Cohesion: 0.07
Nodes (3): GmapsNotificationListener, NavForegroundService, Republisher

### Community 3 - "Protocol & CLI Core 3"
Cohesion: 0.05
Nodes (38): AudioCue, Arrive, Hazard, Left, None, Overspeed, Prep, Reroute (+30 more)

### Community 4 - "AMOLED 8-Bit Map Renderer"
Cohesion: 0.09
Nodes (18): Bip6EngineHandle, Bip6LayoutMode, Overlay, Solid, RenderTheme, Amoled, Light, apply_amoled_lut() (+10 more)

### Community 5 - "GitHub Actions CI/CD"
Cohesion: 0.06
Nodes (31): runs-on, steps, ANDROID_KEY_ALIAS, ANDROID_KEY_PASSWORD, ANDROID_KEYSTORE_PASSWORD, ANDROID_KEYSTORE_PATH, GH_TOKEN, jobs (+23 more)

### Community 6 - "Bip 6 Cockpit, Voice & Failover"
Cohesion: 0.10
Nodes (20): applyNav(), bindPhysicalButtons(), build(), decodeRoutePack(), drawManeuverBadge(), formatDist(), formatEta(), initAudioPlayer() (+12 more)

### Community 7 - "Protocol & CLI Core 7"
Cohesion: 0.09
Nodes (22): Cli, Commands, ExportTs, GpxReplay, Mbtiles, ParseGmaps, Render, Route (+14 more)

### Community 8 - "R-Tree & Kalman Spatial FSM"
Cohesion: 0.14
Nodes (10): compute_haptic(), compute_wake_hint(), EARTH_RADIUS_M, format_duration_short(), haptic_and_wake_boost_near_turn(), haversine_m(), off_route_hysteresis_requires_three_ticks(), RouteIndex (+2 more)

### Community 9 - "Protocol & CLI Core 9"
Cohesion: 0.22
Nodes (17): GeoPoint, build_route_pack(), compute_route(), ComputedRoute, derive_steps_from_polyline(), map_valhalla_maneuver(), parse_overpass_hazards(), PlaceSuggestion (+9 more)

### Community 10 - "GitHub Actions CI/CD"
Cohesion: 0.11
Nodes (18): run, jobs, rust-core, name, on, push, workflow_dispatch, paths (+10 more)

### Community 11 - "GitHub Actions CI/CD"
Cohesion: 0.11
Nodes (17): runs-on, steps, jobs, build-bip6-zpk, name, on, push, workflow_dispatch (+9 more)

### Community 12 - "SQLite MBTiles Storage"
Cohesion: 0.20
Nodes (3): SavedPlace, mbtiles_roundtrip_and_stats(), MbTilesStore

### Community 13 - "Protocol & CLI Core 13"
Cohesion: 0.13
Nodes (8): VehicleMode, Bus, Car, Motorcycle, Walk, angle_diff_deg(), heading_filter_locks_when_stationary(), HeadingFilter

### Community 14 - "Android JNI Rust Bridge"
Cohesion: 0.25
Nodes (4): Java_id_bip6_nav_RustCoreBridge_nativeIsRunning(), Java_id_bip6_nav_RustCoreBridge_nativeStartServer(), SERVER_STARTED, started_flag()

### Community 15 - "Router, Search & G-Maps Anti-Jitter"
Cohesion: 0.20
Nodes (11): GmapsNotificationInput, extract_distance_meters(), extract_minutes(), extract_parenthesized_distance(), extract_street_name(), gmaps_progress_style_and_anti_jitter_filter(), parse_gmaps_indonesian_right_turn(), parse_gmaps_notification() (+3 more)

### Community 16 - "Protocol & CLI Core 16"
Cohesion: 0.14
Nodes (13): ManeuverType, Arrive, Idle, Roundabout, SharpLeft, SharpRight, SlightLeft, SlightRight (+5 more)

### Community 17 - "Astryx Control Dashboard"
Cohesion: 0.23
Nodes (5): App(), formatDist(), HazardBadge, MbtilesStats, NavPayload

### Community 18 - "Bip 6 Cockpit, Voice & Failover"
Cohesion: 0.21
Nodes (4): handleGetNav(), onRequest(), pushMapToWatch(), pushRoutePack()

### Community 19 - "Android Cockpit & ProgressStyle Bridge"
Cohesion: 0.22
Nodes (5): LiveNavState, MainActivity, MetricItem(), SearchItem, StatusPill()

### Community 21 - "Router, Search & G-Maps Anti-Jitter"
Cohesion: 0.25
Nodes (6): dirty_frame_gate_skips_tiny_jitter(), FrameGateState, should_rerender(), GmapsFilterState, AppInner, NavFsm

## Knowledge Gaps
- **57 isolated node(s):** `Serve`, `Render`, `Route`, `RoutePack`, `Mbtiles` (+52 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 240 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **3 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `GeoPoint` connect `Protocol & CLI Core 9` to `Axum Local HTTP Server`, `Protocol & CLI Core 3`, `AMOLED 8-Bit Map Renderer`, `Protocol & CLI Core 7`, `R-Tree & Kalman Spatial FSM`, `Router, Search & G-Maps Anti-Jitter`, `Router, Search & G-Maps Anti-Jitter`?**
  _High betweenness centrality (0.065) - this node is a cross-community bridge._
- **Are the 6 inferred relationships involving `render_map_png()` (e.g. with `.render_offline_frame()` and `run_cli()`) actually correct?**
  _`render_map_png()` has 6 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Serve`, `Render`, `Route` to the rest of the system?**
  _57 weakly-connected nodes found - possible missing edges._
- **Should `Axum Local HTTP Server` be split into smaller, more focused modules?**
  _Cohesion score 0.09000584453535944 - nodes in this community are weakly interconnected._
- **Why does `MbTilesStore` connect `SQLite MBTiles Storage` to `Axum Local HTTP Server`, `AMOLED 8-Bit Map Renderer`, `Protocol & CLI Core 7`?**
  _High betweenness centrality (0.039) - this node is a cross-community bridge._
- **Are the 13 inferred relationships involving `run_cli()` (e.g. with `export_typescript_definitions()` and `fetch_tile_online()`) actually correct?**
  _`run_cli()` has 13 INFERRED edges - model-reasoned connections that need verification._
- **Should `Android Cockpit & ProgressStyle Bridge` be split into smaller, more focused modules?**
  _Cohesion score 0.07164404223227752 - nodes in this community are weakly interconnected._