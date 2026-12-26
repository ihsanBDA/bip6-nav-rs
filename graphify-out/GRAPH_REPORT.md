# Graph Report - bip6-nav-rs  (2026-12-26)

## Corpus Check
- 23 files · ~18,353 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 503 nodes · 972 edges · 23 communities (18 shown, 5 thin omitted)
- Extraction: 94% EXTRACTED · 6% INFERRED · 0% AMBIGUOUS · INFERRED: 60 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- Router, Search & G-Maps
- Axum Local HTTP Server
- AMOLED 8-Bit Map Renderer
- Hardened Android Shell
- Protocol & CLI Core 4
- GitHub Actions CI/CD
- Hardened Android Shell
- Bip 6 Watch App
- GitHub Actions CI/CD
- SQLite MBTiles Storage
- GitHub Actions CI/CD
- Hardened Android Shell
- Android JNI Rust Bridge
- Protocol & CLI Core 13
- Astryx Control Dashboard
- Bip 6 Watch App
- Protocol & CLI Core 16
- Protocol & CLI Core 17
- Protocol & CLI Core 18
- Hardened Android Shell
- Protocol & CLI Core 20
- Bip 6 Watch App
- Protocol & CLI Core 22

## God Nodes (most connected - your core abstractions)
1. `GeoPoint` - 30 edges
2. `VehicleMode` - 23 edges
3. `ManeuverType` - 23 edges
4. `render_map_png()` - 21 edges
5. `run_cli()` - 18 edges
6. `build_route_pack()` - 16 edges
7. `parse_gmaps_notification()` - 16 edges
8. `SharedState` - 16 edges
9. `NavForegroundService` - 16 edges
10. `derive_steps_from_polyline()` - 15 edges

## Surprising Connections (you probably didn't know these)
- `run_cli()` --calls--> `export_typescript_definitions()`  [INFERRED]
  bip6-nav-core/src/main.rs → bip6-nav-core/src/protocol.rs
- `run_cli()` --calls--> `render_map_png()`  [INFERRED]
  bip6-nav-core/src/main.rs → bip6-nav-core/src/renderer.rs
- `run_cli()` --calls--> `build_route_pack()`  [INFERRED]
  bip6-nav-core/src/main.rs → bip6-nav-core/src/router.rs
- `run_cli()` --calls--> `compute_route()`  [INFERRED]
  bip6-nav-core/src/main.rs → bip6-nav-core/src/router.rs
- `run_cli()` --calls--> `derive_steps_from_polyline()`  [INFERRED]
  bip6-nav-core/src/main.rs → bip6-nav-core/src/router.rs

## Import Cycles
- None detected.

## Communities (23 total, 5 thin omitted)

### Community 0 - "Router, Search & G-Maps"
Cohesion: 0.06
Nodes (46): GeoPoint, GmapsNotificationInput, RoutePack, RoutePackStep, VehicleMode, Bus, Car, Motorcycle (+38 more)

### Community 1 - "Axum Local HTTP Server"
Cohesion: 0.08
Nodes (32): Bip6LayoutMode, Overlay, Solid, FrameGateState, AppInner, BakeReq, build_router(), GpsUpdateReq (+24 more)

### Community 2 - "AMOLED 8-Bit Map Renderer"
Cohesion: 0.09
Nodes (18): Bip6EngineHandle, RenderTheme, Amoled, Light, apply_amoled_lut(), dirty_frame_gate_skips_tiny_jitter(), draw_position_chevron(), draw_tactical_grid() (+10 more)

### Community 4 - "Protocol & CLI Core 4"
Cohesion: 0.09
Nodes (24): Cli, Commands, ExportTs, GpxReplay, Mbtiles, ParseGmaps, Render, Route (+16 more)

### Community 5 - "GitHub Actions CI/CD"
Cohesion: 0.06
Nodes (30): runs-on, steps, ANDROID_KEY_ALIAS, ANDROID_KEY_PASSWORD, ANDROID_KEYSTORE_PASSWORD, ANDROID_KEYSTORE_PATH, GH_TOKEN, jobs (+22 more)

### Community 7 - "Bip 6 Watch App"
Cohesion: 0.11
Nodes (16): applyNav(), bindPhysicalButtons(), build(), decodeRoutePack(), drawManeuverArrow(), formatDist(), formatEta(), loadCachedPack() (+8 more)

### Community 8 - "GitHub Actions CI/CD"
Cohesion: 0.11
Nodes (18): run, jobs, rust-core, name, on, push, workflow_dispatch, paths (+10 more)

### Community 9 - "SQLite MBTiles Storage"
Cohesion: 0.18
Nodes (3): SavedPlace, mbtiles_roundtrip_and_stats(), MbTilesStore

### Community 10 - "GitHub Actions CI/CD"
Cohesion: 0.11
Nodes (17): runs-on, steps, jobs, build-bip6-zpk, name, on, push, workflow_dispatch (+9 more)

### Community 12 - "Android JNI Rust Bridge"
Cohesion: 0.27
Nodes (4): Java_id_bip6_nav_RustCoreBridge_nativeIsRunning(), Java_id_bip6_nav_RustCoreBridge_nativeStartServer(), SERVER_STARTED, started_flag()

### Community 13 - "Protocol & CLI Core 13"
Cohesion: 0.15
Nodes (12): ManeuverType, Arrive, Idle, Roundabout, SharpLeft, SharpRight, SlightLeft, SlightRight (+4 more)

### Community 14 - "Astryx Control Dashboard"
Cohesion: 0.23
Nodes (5): App(), formatDist(), HazardBadge, MbtilesStats, NavPayload

### Community 15 - "Bip 6 Watch App"
Cohesion: 0.21
Nodes (4): handleGetNav(), onRequest(), pushMapToWatch(), pushRoutePack()

### Community 16 - "Protocol & CLI Core 16"
Cohesion: 0.18
Nodes (11): AudioCue, Arrive, Hazard, Left, None, Overspeed, Reroute, Right (+3 more)

### Community 17 - "Protocol & CLI Core 17"
Cohesion: 0.22
Nodes (9): HapticPattern, ArriveChime, HazardWarn, None, OverspeedPulse, Prep150m, TurnLeft2x, TurnRight1xLong (+1 more)

### Community 18 - "Protocol & CLI Core 18"
Cohesion: 0.29
Nodes (3): export_ts_contains_nav_payload(), export_typescript_definitions(), MbtilesStats

### Community 20 - "Protocol & CLI Core 20"
Cohesion: 0.29
Nodes (6): HazardBadge, NavPayload, WakeHint, Boost2000nit, Dim, Normal

### Community 22 - "Protocol & CLI Core 22"
Cohesion: 0.33
Nodes (5): HazardKind, FuelStation, RailCrossing, SharpCurve, SpeedCamera

## Knowledge Gaps
- **54 isolated node(s):** `Serve`, `Render`, `Route`, `RoutePack`, `Mbtiles` (+49 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 218 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **5 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `VehicleMode` connect `Router, Search & G-Maps` to `Axum Local HTTP Server`, `Protocol & CLI Core 4`, `Protocol & CLI Core 18`, `Protocol & CLI Core 20`?**
  _High betweenness centrality (0.032) - this node is a cross-community bridge._
- **Are the 6 inferred relationships involving `render_map_png()` (e.g. with `.render_offline_frame()` and `run_cli()`) actually correct?**
  _`render_map_png()` has 6 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Serve`, `Render`, `Route` to the rest of the system?**
  _54 weakly-connected nodes found - possible missing edges._
- **Should `Router, Search & G-Maps` be split into smaller, more focused modules?**
  _Cohesion score 0.06185919343814081 - nodes in this community are weakly interconnected._
- **Why does `GeoPoint` connect `Router, Search & G-Maps` to `Axum Local HTTP Server`, `AMOLED 8-Bit Map Renderer`, `Protocol & CLI Core 4`, `Protocol & CLI Core 18`?**
  _High betweenness centrality (0.030) - this node is a cross-community bridge._
- **Are the 13 inferred relationships involving `run_cli()` (e.g. with `export_typescript_definitions()` and `fetch_tile_online()`) actually correct?**
  _`run_cli()` has 13 INFERRED edges - model-reasoned connections that need verification._
- **Should `Axum Local HTTP Server` be split into smaller, more focused modules?**
  _Cohesion score 0.07932310946589106 - nodes in this community are weakly interconnected._