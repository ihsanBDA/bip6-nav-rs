# bip6-nav-core

Core navigasi, spatial matching, offline MBTiles storage, renderer peta AMOLED `390×268` (dan overlay `390×450`), parser GPX/Google Maps, serta server HTTP lokal (`127.0.0.1:8765`) yang ditulis dalam Rust untuk **Amazfit Bip 6** (re-arsitektur *clean-room* dari `just-era/amazfit-balance2-nav`).

`bip6-nav-core` dijalankan sebagai:
1. **CLI standalone (Linux/PC)** untuk simulasi GPS/GPX replay, benchmark render PNG 8-bit, pre-bake peta offline MBTiles, parsing notifikasi Google Maps/Waze, export `protocol.d.ts`, dan inspeksi `route-pack`.
2. **Daemon server lokal** (`127.0.0.1:8765`) yang melayani Zepp OS Side Service, shell Android, dan dashboard kontrol Astryx (`GET /ui`).
3. **Library Android JNI** (`--profile android` -> `libbip6_nav_core.so`) yang dipanggil oleh shell Kotlin tipis.

## Inputs

- **Subcommand CLI**:
  - `bip6-nav-core serve --bind 127.0.0.1:8765 [--mbtiles <path>] [--ui-dir <dir>]` — menjalankan HTTP server lokal.
  - `bip6-nav-core render --lat <f64> --lon <f64> --heading <f64> --zoom <14..18> [--gpx <file>] [--theme amoled|light] [--layout solid|overlay] [--offline-only] [--mbtiles <path>] --out <map.png>` — merender 1 frame peta sebagai 8-bit Indexed PNG (pure-Rust `color_quant` + `png`).
  - `bip6-nav-core route --from <lat,lon> --to <lat,lon> --mode <car|motorcycle|walk|bus> [--format json|route-pack]` — menghitung rute via Valhalla (fallback OSRM) atau memaketkan polyline terkompresi `<= 8192` byte.
  - `bip6-nav-core route-pack --gpx <file> [--max-bytes 8192] --out <pack.json>` — membuat paket rute offline terkompresi untuk Phone-Free Failover Mode di Bip 6.
  - `bip6-nav-core mbtiles init --out <city.mbtiles>` — membuat database SQLite MBTiles 1.3 kosong.
  - `bip6-nav-core mbtiles bake --bbox <min_lon,min_lat,max_lon,max_lat> --zooms <14-17> --out <city.mbtiles>` — mengunduh & menyimpan tile OSM/Carto/OpenTopoMap ke satu file SQLite MBTiles.
  - `bip6-nav-core mbtiles stats --path <city.mbtiles>` — menampilkan statistik tile & ukuran MBTiles.
  - `bip6-nav-core gpx-replay --file <track.gpx> [--speed <kmh>] [--mode <car|motorcycle|walk|bus>]` — memutar ulang track GPX melalui R-Tree snapping + Kalman heading smoothing.
  - `bip6-nav-core parse-gmaps --title <str> --text <str>` — mem-parsing notifikasi Google Maps / Waze (ID/EN) ke `NavPayload` JSON.
  - `bip6-nav-core export-ts --out <protocol.d.ts>` — menulis definisi TypeScript dari struct Rust (`ts-rs`).
- **Input file**: file `.gpx` / `.kml`, database SQLite `.mbtiles`, JSON config/saved places.
- **Request HTTP (`127.0.0.1:8765`)**:
  - `GET /nav?zoom=<14..18>&mode=<solid|overlay>`
  - `GET /map.png?v=<seq>`
  - `GET /route-pack`
  - `GET /tile/{z}/{x}/{y}.png`
  - `GET /api/state`, `GET /api/mbtiles/stats`
  - `POST /api/gps`, `POST /api/gmaps-notify`, `POST /api/route`, `POST /api/gpx`, `POST /api/simulate/step`, `POST /api/mbtiles/bake`, `POST /api/mode`
  - `GET /ui` — Astryx Web Control Dashboard (`web-dashboard/dist`).

## Outputs

- **Exit codes**:
  - `0` — perintah berhasil.
  - `1` — error input/validasi/file/jaringan (pesan satu baris ke `stderr`).
  - `2` — argumen/flag CLI tidak dikenal.
- **Stdout**: JSON terstruktur (untuk `route`, `gpx-replay`, `parse-gmaps`, `mbtiles stats`) atau ringkasan teks deterministik.
- **File yang ditulis**: output PNG 8-bit terkuantisasi (`390×268` solid atau `390×450` overlay, target `<= 18 KB`), file `.mbtiles` (SQLite MBTiles 1.3), `pack.json` (`<= 8192 B`), dan `protocol.d.ts`.

## Errors

- Koordinat di luar rentang (`lat` bukan `[-90, 90]`, `lon` bukan `[-180, 180]`), `zoom` di luar `14..=18`, atau `mode` tidak dikenal → pesan error satu baris ke `stderr`, exit code `1`.
- File GPX/MBTiles tidak ditemukan atau korup → pesan error jelas ke `stderr` tanpa panic, exit code `1`.
- String non-ASCII (nama jalan/tempat Unicode, aksen, emoji) → dipotong aman di batas karakter UTF-8 (bukan byte offset), tidak boleh panic.
- Upstream tile/routing HTTP `403/418/429/5xx` atau offline → circuit-breaker otomatis + fallback provider + sajikan cache MBTiles / vector grid fallback.

## Out of scope

- Multi-watch bloat untuk 27 model Amazfit lain selain **Amazfit Bip 6** (`deviceSource`: `9765120`, `9765121`, `10158337`).
- Integrasi **Huawei Wear Engine SDK** (`watch-huawei-lite/`, `watch-huawei-arkts/`).
- Kompilasi Rust/Wasm langsung ke jam tangan Bip 6 (Zepp OS 4.5 menjalankan bytecode QuickJS `.bin` dari JS/TS).
- Hardcoded signing keystore atau global `usesCleartextTraffic="true"` pada companion Android.
- Otomasi `rust-anything spec approve` (persetujuan case hanya dilakukan manual oleh user).

## Open questions

- [x] Target mode UI default di Amazfit Bip 6: **Solid HUD (`390×268` map viewport — transfer BLE terkecil & tercepat)** dengan toggle runtime ke **Full-Screen Overlay (`390×450`)**.
- [x] Prioritas cakupan fitur OP untuk rilis v1: **Semua 8 fitur OP diaktifkan sejak v1** (BLE Turbo 8-bit AMOLED, 2 Tombol Fisik, Speaker OPUS/Chime, Haptic Morse, Failover GPS/Kompas, Sunlight 2000-Nit + Smart Wake-on-Turn, Motor-ID Hazard Radar, dan G-Maps/Waze Notification Bridge).
- [x] Sumber Android signing & build: **Rust Core + Bip 6 `.zpk` dibangun & diverifikasi lokal (`cargo` + `zeus-cli`); Android APK + JNI `.so` dibangun via GitHub Actions CI (`cargo-ndk` + Gradle)** agar disk host tetap bersih.
- [x] Astryx Web Control Dashboard (`GET /ui`): **dibangun sebagai static asset di `web-dashboard/dist/` dan disajikan langsung oleh `bip6-nav-core serve`**.
- [x] Format default paket offline `route-pack` di Bip 6: **compact quantized JSON (`<= 8192` byte)** dengan delta integer `1e5` agar mudah di-parse cepat & aman di QuickJS.
- [x] Ambang kecepatan *Kalman/Low-Pass Heading Lock* default: **`< 3.0 km/j` (Motor/Car/Bus)** dan **`< 1.2 km/j` (Jalan Kaki)** untuk mengunci orientasi peta saat berhenti.
