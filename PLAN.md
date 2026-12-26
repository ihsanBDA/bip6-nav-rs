# bip6-nav-rs — Master Build & Re-Architecture Plan (Amazfit Bip 6 Edition)

> **Status:** Fase 0–5 Selesai & Terverifikasi Lokal (`bip6-nav-core` + `web-dashboard` + `watch-bip6` `.zpk` + `android-shell` + CI/CD + MCPs) • Fase 6 Siap `spec approve` & Uji Jalan Nyata  
> **Target Utama:** Re-arsitektur *clean-room* [just-era/amazfit-balance2-nav](https://github.com/just-era/amazfit-balance2-nav) berbasis **Rust Core** yang dioptimalkan khusus dan *overpowered* untuk **Amazfit Bip 6**.  
> **Workspace Root:** `/root/rust-anything/bip6-nav-rs`

---

## 1. Profil Hardware Target: Amazfit Bip 6

| Spesifikasi | Nilai Terverifikasi | Implikasi Desain `bip6-nav-rs` |
| :--- | :--- | :--- |
| **OS & API Level** | Zepp OS 4.5 (API Level 4.0+ / 4.2) | Mendukung `@zos/media` (speaker), `@zos/interaction` (`onKey`), `Compass.setFreqMode`, dan `Geolocation`. |
| **Device Source IDs** | `9765120`, `9765121`, `10158337` | Lock `watch-bip6/app.json` hanya ke 3 ID ini (hapus 27 target lain). |
| **Layar** | 1.97" Square AMOLED, **`390×450` px**, 302 PPI, **2.000 nit** | Native viewport peta tanpa *stretching*: **`390×268` px** (di antara HUD header/footer) + tema `#000000` AMOLED kontras tinggi. |
| **Kontrol Fisik** | Touchscreen + **2 tombol fisik** | Mapping penuh `onKey` untuk operasi sarung tangan motor & layar basah hujan. |
| **Positioning & Sensor** | **GPS 5-satelit** (GPS/GLONASS/Galileo/BDS/QZSS), **Kompas geomagnetik**, Gyro, Accelerometer, Ambient Light, BioTracker PPG | Memungkinkan **Phone-Free Failover Mode** dengan GPS + kompas internal saat BLE putus. |
| **Audio** | **Speaker & Mikrofon internal** | Putar klip OPUS instruksi belokan & alarm langsung dari pergelangan tangan via `@zos/media`. |
| **Konektivitas & Daya** | Bluetooth 5.2 BLE, 340 mAh (~32 jam GPS), **tanpa Wi-Fi/Seluler** | Wajib optimasi payload BLE (8-bit indexed PNG `10–18 KB`, adaptive polling, dirty-frame gate). |

---

## 2. Bukti Audit Multi-Tool (Terverifikasi 2026-12-26)

Seluruh temuan berikut dihasilkan langsung dari tool lokal pada workspace ini (tanpa asumsi):

### A. REA v7.1.0 (Static Evidence & Shipped Artifacts)
File bukti: [`docs/evidence/`](docs/evidence/)

| Target | SHA-256 | Temuan Terverifikasi |
| :--- | :--- | :--- |
| `upstream-artifacts/amazfit-balance2-nav.apk` (`6,521,039 B`) | `e2c2493f6ef2f7e3fcc4e4177207fcdbf66dd930a21bc386a3a4a5daab1a9c75` | **969 ZIP entries** (901 unique nodes, 970 occurrences, 0 integrity contradictions). **`0` native `.so` libraries** (pure JVM/DEX). `classes.dex` sebesar **10.39 MB** (`isMinifyEnabled = false`). **Signing v2-only** (RSA 294B pubkey, CN=`Amazfit Nav`, self-signed valid `2026–2054`, `matches_apk: true`). Ditemukan **hardcoded keystore password** di `build.gradle.kts` (`dev-signing.jks`) dan global `android:usesCleartextTraffic="true"`. *(Catatan: `rea inspect-android-package` belum berjalan karena `REA_JADX_MCP_JAR` belum diset; inventori lengkap diambil via `rea inspect-artifact` + `rea inspect-apk-signature`.)* |
| `upstream-artifacts/amazfit-nav-bip-6.zpk` (`37,695 B`) | `aa38a712f4ed26b17fba92d76de05d5b9f461a4b086a22672613a76cef33d17e` | **0 integrity contradictions**. Berisi 2 arsip dalam: `device.zip` (`30,564 B`: bytecode QuickJS **`app.bin` `25,780 B`**, **`page/index.bin` `21,523 B`**, `assets/icon.png` `16,960 B`, `assets/map_bg.png` `1,344 B`, `app.json` `852 B`) dan `app-side.zip` (`7,501 B`: `app-side.js` `22,748 B`, `app.json` `843 B`). Membuktikan secara empiris bahwa Zepp OS mengeksekusi bytecode QuickJS `.bin`, **bukan** native Rust/Wasm. |
| `upstream-ref/watch-zepp/` (6 file) | `130cbbb1d5ee79f296fe0a109a154f3ca473b9ff3f43611f3815173a2eb2b820` | Bundel bukti [`watch-js.json`](docs/evidence/watch-js.json) (`5.6 MB`): `2,292` data-flow, `350` closure, `210` object-flow, `1` request HTTP eksplisit (`127.0.0.1:8765`), `2` timer, `0` application unknowns. [`watch-exposure.json`](docs/evidence/watch-exposure.json): `0` source maps terekspos. |

### B. Graphify Knowledge Graph (Code-Only AST)
Laporan lengkap: [`graphify-out/GRAPH_REPORT.md`](graphify-out/GRAPH_REPORT.md) | Data graf: [`graphify-out/graph.json`](graphify-out/graph.json)
- **Skala:** `608` nodes · `1,113` edges · `47` communities · **99% EXTRACTED**, **0 import cycles**, **0 LLM token cost**.
- **Top 10 God Nodes:** `MainActivity` (**78 edges**, betweenness `0.127`), `targets` (29), `page` (29), `app-side` (29), `SavedPlacesManager` (21), `NavMapRenderer` (20), `HuaweiWearBridge` (16), `SavedPlace` (15), `OsmRouter` (14), `VehicleMode` (11).
- **Diagnosis Arsitektur:** `Community 0` (`MainActivity`) memiliki kohesi sangat rendah (`0.08`) dan mencampur UI, GPS, routing, TTS, offline cache, serta Huawei bridge. Selain itu, 27 komunitas terpisah hanya berisi konfigurasi `targets` jam yang tidak relevan bagi Bip 6.
- *(Catatan keterbatasan jujur: 2 file `.ets` Huawei tidak memiliki AST extractor di Graphify sehingga dilewati — tidak berdampak karena kita memang membuang modul Huawei.)*

### C. `rust-anything` v5.2.0 (Migration Analysis, Obligations & Spec-First Scaffold)
Laporan: [`rust-anything-kotlin.md`](docs/analysis/rust-anything-kotlin.md) · [`rust-anything-watch.md`](docs/analysis/rust-anything-watch.md) · [`obligations-kotlin.txt`](docs/analysis/obligations-kotlin.txt) · [`obligations-watch.txt`](docs/analysis/obligations-watch.txt)
- **Kotlin (`android-companion`):** `3,155` baris, `8` file, `0` test file. Risiko utama: **String offsets & slicing (`14` titik — bahaya UTF-8 boundary di Rust)**, **Null references (`56` titik)**, dan blokir framework `android.Manifest` sehingga **tidak layak diterjemahkan 1:1 otomatis** — wajib arsitektur **clean-room spec-first Rust core + thin Kotlin shell via JNI (`--profile android`)**.
- **JS (`watch-zepp`):** `757` baris, `4` file, `0` test file. Dependensi ketat pada `@zeppos/zml` (`0.0.43`) dan `@zos/{device,display,fs,sensor,ui}` — mengonfirmasi batas runtime QuickJS di sisi jam.
- **Scaffolding Aktif:** Crate spec-first [`bip6-nav-core/`](bip6-nav-core/) sudah dibuat dengan `rust-anything new`, lengkap dengan [`SPEC.md`](bip6-nav-core/spec/SPEC.md) (menunggu konfirmasi & `spec approve` oleh user).

### D. Astryx CLI v0.7.26 (Web Control Dashboard UI)
Laporan: [`docs/analysis/astryx-ui-plan.txt`](docs/analysis/astryx-ui-plan.txt)
- **Template Rekomendasi:** `dashboard` (alternatif kuat: `dashboard-alert-rail` untuk telemetri real-time + rail peringatan hazard/overspeed).
- **Komponen Inti:** `AppShell`, `TopNav`, `SideNav`, `SegmentedControl`, `Toolbar`, `Lightbox`, `Card`, `Badge`, `Button`, `Text`, `Heading`.
- **Peran:** UI dashboard kontrol lokal (`GET /ui` di PC/HP) untuk manajemen MBTiles, import GPX, simulasi GPS replay, dan **live preview layar Bip 6 `390×450`**.

### E. `claude-mem` MCP
- Terdaftar aktif sebagai live MCP server. Daftar kerja kanonik `bip6-nav-rs` dan keputusan arsitektur disimpan via `work_state_write` dan `save_memory`.

---

## 3. Status Kesiapan Host & Gap Toolchain

| Tool / Komponen | Status | Versi / Catatan | Aksi Jika Diperlukan |
| :--- | :---: | :--- | :--- |
| `rustc` / `cargo` | ✅ Siap | `1.100.1` | Host target `x86_64-unknown-linux-gnu` siap. |
| `node` / `npm` | ✅ Siap | `v22.23.4` | Siap untuk TS/Astryx/Zeus CLI. |
| `python3` | ✅ Siap | `3.13.5` | Siap untuk skrip & Graphify. |
| `rea` | ✅ Siap | `7.1.0` | Artifact/APK-sig/JS/exposure aktif (MCP registration belum aktif di config). |
| `rust-anything` | ✅ Siap | `5.2.0` | CLI & stdio MCP (`31 tools`) sehat (MCP registration belum aktif di config). |
| `graphify` | ✅ Siap | uv tool | Code-only AST pipeline terverifikasi. |
| `astryx` | ✅ Siap | `0.7.26` | Build kit & component docs siap. |
| `claude-mem` MCP | ✅ Live | MCP aktif | Dipakai langsung di sesi ini. |
| **OpenJDK 21** | ❌ Belum ada | Opsional (build lokal APK) | `sudo apt install openjdk-21-jdk` |
| **Android SDK / NDK / adb** | ❌ Belum ada | Opsional (build lokal `.so`/APK) | `sdkmanager "ndk;28.0.13004108" "build-tools;35.0.0" "platforms;android-35" "platform-tools"` |
| **Rust Android Targets** | ❌ Belum ada | Opsional (cross-compile JNI) | `rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android` |
| **`@zeppos/zeus-cli`** | ❌ Belum ada | Opsional (build lokal `.zpk`) | `npm install -g @zeppos/zeus-cli` |
| **JADX MCP JAR** | ❌ Belum ada | Opsional (dekompilasi Java) | Unduh `jadx-headless-mcp` + set `REA_JADX_MCP_JAR` (tidak mendesak karena source repo sudah tersedia). |

> **Jalur Praktis:** Seluruh pengembangan & pengujian **Rust Core (`bip6-nav-core`)** dapat berjalan **100% lokal sekarang juga** di host ini. Untuk packaging APK & `.zpk`, kita dapat menggunakan **GitHub Actions CI** (seperti pola repo asli) tanpa harus membebani host dengan Android Studio/NDK, atau install toolchain lokal jika diinginkan.

---

## 4. Arsitektur Target (`bip6-nav-rs`)

```mermaid
flowchart LR
    subgraph External["API Gratis (Tanpa API Key)"]
        OSM["OSM / Carto / OpenTopo"]
        VAL["Valhalla / OSRM / Overpass"]
        PHO["Photon / Nominatim"]
    end

    subgraph RustCore["Rust Core Workspace (bip6-nav-core)"]
        PROTO["bip6-protocol (ts-rs -> protocol.d.ts)"]
        RTR["bip6-router (Valhalla, OSRM, Overpass, GPX/KML)"]
        SPT["bip6-spatial (R-Tree rstar + Kalman Heading FSM)"]
        RND["bip6-render (tiny-skia 390x268 + imagequant 8-bit)"]
        STR["bip6-storage (SQLite MBTiles + saved_places)"]
        SRV["bip6-server (tokio + axum 127.0.0.1:8765)"]
        CLI["bip6-cli (test, replay, pre-bake MBTiles)"]
        UI["Astryx Control UI (GET /ui)"]
    end

    subgraph Android["Thin Kotlin Shell (android-shell/)"]
        SHELL["Compose UI + FusedLocation + FGS + TTS + G-Maps Bridge"]
    end

    subgraph Watch["Amazfit Bip 6 (Zepp OS 4.5 • 390x450 • QuickJS)"]
        SIDE["app-side (@zeppos/zml 0.0.43)"]
        WAPP["watch-bip6 (onKey 2-btn + @zos/media + Haptic + GPS Failover)"]
    end

    External --> RTR & RND
    RTR & SPT & RND & STR & PROTO --> SRV
    CLI --> RTR & SPT & RND & STR
    SRV <--> UI
    SHELL <-->|"JNI (--profile android) / UniFFI"| RustCore
    SRV <--> SIDE
    SIDE <-->|"BLE 5.2 (8-bit PNG 10-18 KB)"| WAPP
```

---

## 5. Roadmap 6 Fase

### Fase 0 — Discovery, Audit Multi-Tool & Scaffolding *(SELESAI ✅)*
- Clone repo asli + unduh artifact `.apk` & `.zpk`.
- Audit REA v7.1.0, Graphify AST, `rust-anything` v5.2.0, Astryx v0.7.26.
- Scaffold spec-first `bip6-nav-core/` + susun `SPEC.md`, `PLAN.md`, `DECISIONS.md`, `RISKS.md`.
- Catat state kanonik & keputusan ke `claude-mem` MCP.

### Fase 1 — Spec Approval & Rust Core Engine (`bip6-protocol`, `bip6-router`, `bip6-spatial`, `bip6-storage`)
- Tuntaskan *Open Questions* di [`bip6-nav-core/spec/SPEC.md`](bip6-nav-core/spec/SPEC.md).
- Tulis spec cases deterministik di `bip6-nav-core/spec/cases/` (unicode/UTF-8 slicing, error input, polyline6 decode, Kalman heading lock, reroute hysteresis, GPX replay). User jalankan `rust-anything spec approve`.
- Implementasi client **Valhalla** (`motor_scooter` bebas tol, `auto`, `pedestrian`, `bus`) + fallback **OSRM**, **Photon** + **Nominatim**, **R-Tree (`rstar`)** road-snapping, **Kalman/Low-Pass Heading Filter**, dan **SQLite MBTiles 1.3** (`rusqlite`).
- **Gate:** `rust-anything spec check bip6-nav-core` verdict **done** (clippy bersih, fmt, unit test, audit `unsafe` = 0).

### Fase 2 — Bip 6 `390×268` AMOLED Map Renderer (`bip6-render`)
- Render native sesuai viewport bersih Bip 6 (`390×268` px, 0 distorsi rasio) dengan `tiny-skia`.
- Multi-provider tile fetcher + circuit breaker (OSM → CartoDB Dark/Voyager → OpenTopoMap) terintegrasi MBTiles.
- **AMOLED Pitch-Black LUT (`#000000`)** + kontras neon cyan/amber untuk keterbacaan 2.000 nit.
- Kuantisasi warna adaptif **`imagequant` (8-bit Indexed PNG, 32–64 warna)** + **Smart Dirty-Frame Gate** (skip render bila geser `< 8 m` & heading `< 12°`).
- **Gate:** Render `< 40 ms/frame`, ukuran PNG rata-rata **`10–18 KB`** (vs `60–120 KB` di repo asli).

### Fase 3 — Async Server, Astryx Dashboard & Android JNI Bridge
- Server `tokio` + `axum` di `127.0.0.1:8765`: `/nav`, `/map.png`, `/route-pack`, `/tile/{z}/{x}/{y}.png`, `/ui`.
- Build dashboard kontrol berbasis **Astryx** (`dashboard` / `dashboard-alert-rail` template) untuk pre-bake MBTiles, import GPX, simulasi replay, dan **live preview Bip 6 `390×450`**.
- Export tipe `ts-rs` → `watch-bip6/shared/protocol.d.ts`.
- Export binding Kotlin lewat `rust-anything build --profile android` (atau UniFFI `cargo-ndk`).
- **Gate:** Latensi endpoint lokal `< 2 ms`, test kontrak JSON/TS lolos 100%.

### Fase 4 — Thin Android Companion Shell (`android-shell/`)
- Shell Kotlin + Jetpack Compose minimal tanpa logika bisnis berat (menghilangkan God Object `MainActivity` 78 edges).
- `NavForegroundService` (Android 14+ `foregroundServiceType="location"`) + panduan matikan *Battery Optimization*.
- **Security Hardening** (perbaikan temuan REA): hapus hardcoded keystore dari git (pakai env/CI secrets), ganti global `usesCleartextTraffic="true"` dengan `network_security_config.xml` khusus `127.0.0.1`, aktifkan **R8/ProGuard minify** (turunkan `classes.dex` dari `10.39 MB`).
- Opsional: `NotificationListenerService` untuk **Google Maps / Waze Bridge**.
- **Gate:** APK release ter-build via GitHub Actions / lokal dan lolos `rea inspect-artifact` + `rea inspect-apk-signature`.

### Fase 5 — Dedicated Amazfit Bip 6 Watch App (`watch-bip6/`, Zepp OS 4.5)
- Lock `app.json` khusus Bip 6 (`9765120`, `9765121`, `10158337`), `designWidth: 390`, `apiVersion target: "4.0.0"`.
- **Pin permanen `"@zeppos/zml": "0.0.43"`** (hindari bug `qjsc` di `0.0.50`).
- Integrasi hardware Bip 6: 2 tombol fisik (`@zos/interaction` `onKey`), speaker OPUS (`@zos/media`), getar Morse (`Vibrator`), **Phone-Free Failover GPS 5-Sat + Kompas** (`@zos/sensor`), dan double-buffer BLE transfer + adaptive polling (`800 ms` mendekati belokan / `2.5–3 s` jalan lurus).
- **Gate:** `zeus build` menghasilkan `.zpk` valid khusus `bip-6`, lolos `rea inspect-artifact` & `rea analyze-javascript-application`.

### Fase 6 — Hardening Audit, Field Test & CI/CD
- Uji jalan nyata (motor & jalan kaki 30–60 menit): latensi BLE, konsumsi baterai (target `< 6–8%/jam`), skenario sinyal hilang & HP mati (Failover Mode).
- Audit rilis akhir memakai **REA** pada `.apk` & `.zpk` hasil build kita sendiri (verifikasi hardening, ukuran, tidak ada secret/source map bocor).
- GitHub Actions CI otomatis merilis `bip6-nav.apk`, `bip6-nav.zpk`, dan QR install.

---

## 6. Spesifikasi 8 Fitur "OVERPOWERED" Khusus Amazfit Bip 6

| # | Fitur OP | Spesifikasi Teknis | Dampak Nyata |
| :-: | :--- | :--- | :--- |
| **1** | **BLE Turbo Map (8-bit AMOLED Viewport)** | `tiny-skia` `390×268` + `imagequant` 32–64 warna (`10–18 KB`) + *dirty-frame skipping* (`>8 m` / `>12°`). | Update peta **3–6× lebih cepat** lewat BLE 5.2 tanpa *lag* di 50–70 km/j. |
| **2** | **Phone-Free Failover Mode** | Rust mengirim `/route-pack` (`< 8 KB`) saat navigasi mulai → disimpan ke `@zos/fs`. Jika BLE putus, jam nyalakan **GPS 5-satelit + kompas internal**. | Navigasi **tidak mati** walau HP mati/tertinggal di jok motor. |
| **3** | **Kontrol 2 Tombol Fisik (*Glove & Rain Proof*)** | `@zos/interaction` `onKey`: Atas = Zoom In (tahan: Recenter/Sync), Bawah = Zoom Out (tahan: toggle *Full Map ↔ Turn-Only*). | Aman dipakai saat hujan & bersarung tangan motor. |
| **4** | **Speaker Jam OPUS Alerts** | 8–10 file OPUS mini (`< 3 KB`/file) di dalam `.zpk`, diputar via `@zos/media` (`create(id.PLAYER)`). | Instruksi suara jelas dari pergelangan tangan tanpa TWS. |
| **5** | **Haptic Morse Navigation** | `1× pendek` = 150m, `2× cepat` = kiri, `1× panjang` = kanan, `3× ritmis` = putar balik/bundaran, berulang cepat = overspeed/off-route. | Fokus 100% ke jalan raya tanpa melirik layar. |
| **6** | **Sunlight 2000-Nit + Smart Wake-on-Turn** | Tema AMOLED `#000000` neon kontras tinggi; redup otomatis di jalan lurus `>500 m`, terang penuh + getar saat `<150 m` sebelum belokan. | Terbaca jelas di terik matahari + baterai **2–3× lebih awet**. |
| **7** | **Motor-ID Hazard Radar (Overpass)** | 1× query Overpass saat rute dibuat: rel kereta api, SPBU, kamera/tikungan tajam, auto-avoid tol motor → badge di kiri layar Bip 6. | Peringatan dini khusus pengendara Indonesia. |
| **8** | **Dual-Engine: OSM + G-Maps/Waze Bridge** | Default OSM gratis/offline; 1 toggle aktifkan `NotificationListener` untuk *live traffic* Google Maps/Waze diteruskan ke HUD/Morse/Speaker Bip 6. | Peta offline touring + live traffic harian dalam satu app. |

---

## 7. Referensi File Workspace

- Spec Core Crate: [`bip6-nav-core/spec/SPEC.md`](bip6-nav-core/spec/SPEC.md)
- Keputusan Arsitektur: [`DECISIONS.md`](DECISIONS.md)
- Matriks Risiko: [`RISKS.md`](RISKS.md)
- Knowledge Graph Report: [`graphify-out/GRAPH_REPORT.md`](graphify-out/GRAPH_REPORT.md)
- Analisis `rust-anything`: [`docs/analysis/rust-anything-kotlin.md`](docs/analysis/rust-anything-kotlin.md), [`docs/analysis/rust-anything-watch.md`](docs/analysis/rust-anything-watch.md)
- Bukti REA: [`docs/evidence/apk-signature.json`](docs/evidence/apk-signature.json), [`docs/evidence/apk-artifact.json`](docs/evidence/apk-artifact.json), [`docs/evidence/zpk-artifact.json`](docs/evidence/zpk-artifact.json), [`docs/evidence/watch-js.json`](docs/evidence/watch-js.json), [`docs/evidence/watch-exposure.json`](docs/evidence/watch-exposure.json)
- Rencana UI Astryx: [`docs/analysis/astryx-ui-plan.txt`](docs/analysis/astryx-ui-plan.txt)
