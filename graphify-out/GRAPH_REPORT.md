# Graph Report - bip6-nav-rs  (2026-12-26)

## Corpus Check
- 22 files · ~16,836 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 463 nodes · 882 edges · 16 communities (14 shown, 2 thin omitted)
- Extraction: 94% EXTRACTED · 6% INFERRED · 0% AMBIGUOUS · INFERRED: 54 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- Router, GPX & G-Maps Parser
- Axum Local HTTP Server
- R-Tree & Kalman Spatial FSM
- Hardened Android Shell
- AMOLED 8-Bit Map Renderer
- Protocol & Shared Types 5
- Hardened Android Shell
- Bip 6 Watch HUD & Failover
- GitHub Actions CI/CD
- GitHub Actions CI/CD
- SQLite MBTiles Storage
- GitHub Actions CI/CD
- Rust CLI Orchestrator
- Astryx Control Dashboard
- Bip 6 Side Service BLE
- ZPK Preview Patcher

## God Nodes (most connected - your core abstractions)
1. `GeoPoint` - 29 edges
2. `VehicleMode` - 23 edges
3. `ManeuverType` - 23 edges
4. `render_map_png()` - 21 edges
5. `run_cli()` - 18 edges
6. `parse_gmaps_notification()` - 16 edges
7. `build_route_pack()` - 15 edges
8. `NavForegroundService` - 15 edges
9. `AudioCue` - 14 edges
10. `RenderTheme` - 14 edges

## Surprising Connections (you probably didn't know these)
- `run_cli()` --calls--> `export_typescript_definitions()`  [INFERRED]
  bip6-nav-core/src/main.rs → bip6-nav-core/src/protocol.rs
- `run_cli()` --calls--> `fetch_tile_online()`  [INFERRED]
  bip6-nav-core/src/main.rs → bip6-nav-core/src/renderer.rs
- `run_cli()` --calls--> `render_map_png()`  [INFERRED]
  bip6-nav-core/src/main.rs → bip6-nav-core/src/renderer.rs
- `run_cli()` --calls--> `run_server()`  [INFERRED]
  bip6-nav-core/src/main.rs → bip6-nav-core/src/server.rs
- `run_cli()` --calls--> `lat_lon_to_tile()`  [INFERRED]
  bip6-nav-core/src/main.rs → bip6-nav-core/src/spatial.rs

## Import Cycles
- None detected.

## Communities (16 total, 2 thin omitted)

### Community 0 - "Router, GPX & G-Maps Parser"
Cohesion: 0.08
Nodes (38): main(), parse_lat_lon_pair(), parse_zoom_range(), run_cli(), GeoPoint, GmapsNotificationInput, RoutePack, RoutePackStep (+30 more)

### Community 1 - "Axum Local HTTP Server"
Cohesion: 0.09
Nodes (28): fetch_tile_online(), FrameGateState, AppInner, BakeReq, build_router(), GpsUpdateReq, GpxUploadReq, handle_get_map() (+20 more)

### Community 2 - "R-Tree & Kalman Spatial FSM"
Cohesion: 0.05
Nodes (36): AudioCue, Arrive, Hazard, Left, None, Overspeed, Reroute, Right (+28 more)

### Community 3 - "Hardened Android Shell"
Cohesion: 0.05
Nodes (3): GmapsNotificationListener, MainActivity, RustCoreBridge

### Community 4 - "AMOLED 8-Bit Map Renderer"
Cohesion: 0.08
Nodes (21): Bip6EngineHandle, Bip6LayoutMode, Overlay, Solid, RenderTheme, Amoled, Light, apply_amoled_lut() (+13 more)

### Community 5 - "Protocol & Shared Types 5"
Cohesion: 0.08
Nodes (23): export_ts_contains_nav_payload(), export_typescript_definitions(), HapticPattern, ArriveChime, HazardWarn, None, OverspeedPulse, Prep150m (+15 more)

### Community 7 - "Bip 6 Watch HUD & Failover"
Cohesion: 0.11
Nodes (16): applyNav(), bindPhysicalButtons(), build(), decodeRoutePack(), drawManeuverArrow(), formatDist(), formatEta(), loadCachedPack() (+8 more)

### Community 8 - "GitHub Actions CI/CD"
Cohesion: 0.08
Nodes (25): runs-on, steps, ANDROID_KEY_ALIAS, ANDROID_KEY_PASSWORD, ANDROID_KEYSTORE_PASSWORD, ANDROID_KEYSTORE_PATH, jobs, build-apk (+17 more)

### Community 9 - "GitHub Actions CI/CD"
Cohesion: 0.11
Nodes (18): run, jobs, rust-core, name, on, push, workflow_dispatch, paths (+10 more)

### Community 10 - "SQLite MBTiles Storage"
Cohesion: 0.18
Nodes (3): SavedPlace, mbtiles_roundtrip_and_stats(), MbTilesStore

### Community 11 - "GitHub Actions CI/CD"
Cohesion: 0.11
Nodes (17): runs-on, steps, jobs, build-bip6-zpk, name, on, push, workflow_dispatch (+9 more)

### Community 12 - "Rust CLI Orchestrator"
Cohesion: 0.14
Nodes (14): Cli, Commands, ExportTs, GpxReplay, Mbtiles, ParseGmaps, Render, Route (+6 more)

### Community 13 - "Astryx Control Dashboard"
Cohesion: 0.23
Nodes (5): App(), formatDist(), HazardBadge, MbtilesStats, NavPayload

### Community 14 - "Bip 6 Side Service BLE"
Cohesion: 0.21
Nodes (4): handleGetNav(), onRequest(), pushMapToWatch(), pushRoutePack()

## Knowledge Gaps
- **54 isolated node(s):** `Serve`, `Render`, `Route`, `RoutePack`, `Mbtiles` (+49 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 207 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **2 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `VehicleMode` connect `Router, GPX & G-Maps Parser` to `Axum Local HTTP Server`, `R-Tree & Kalman Spatial FSM`, `Protocol & Shared Types 5`?**
  _High betweenness centrality (0.035) - this node is a cross-community bridge._
- **Are the 6 inferred relationships involving `render_map_png()` (e.g. with `.render_offline_frame()` and `run_cli()`) actually correct?**
  _`render_map_png()` has 6 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Serve`, `Render`, `Route` to the rest of the system?**
  _54 weakly-connected nodes found - possible missing edges._
- **Should `Router, GPX & G-Maps Parser` be split into smaller, more focused modules?**
  _Cohesion score 0.07562136435748282 - nodes in this community are weakly interconnected._
- **Why does `GeoPoint` connect `Router, GPX & G-Maps Parser` to `Axum Local HTTP Server`, `R-Tree & Kalman Spatial FSM`, `AMOLED 8-Bit Map Renderer`, `Protocol & Shared Types 5`?**
  _High betweenness centrality (0.034) - this node is a cross-community bridge._
- **Are the 13 inferred relationships involving `run_cli()` (e.g. with `export_typescript_definitions()` and `fetch_tile_online()`) actually correct?**
  _`run_cli()` has 13 INFERRED edges - model-reasoned connections that need verification._
- **Should `Axum Local HTTP Server` be split into smaller, more focused modules?**
  _Cohesion score 0.08521303258145363 - nodes in this community are weakly interconnected._