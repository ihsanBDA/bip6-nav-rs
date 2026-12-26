<div align="center">
  <h1>bip6-nav-rs</h1>
  <p><strong>Rust-Powered BLE Turbo AMOLED Turn-by-Turn Navigation &amp; Offline Maps for Amazfit Bip 6 (Zepp OS 4.5)</strong></p>
  <p>
    <img src="https://img.shields.io/badge/Core-Rust%202024%20(unsafe%3D0)-DEA584?style=for-the-badge&logo=rust&logoColor=000" alt="Rust Core" />
    <img src="https://img.shields.io/badge/Watch-Amazfit%20Bip%206%20(390%C3%97450)-00E5FF?style=for-the-badge" alt="Amazfit Bip 6" />
    <img src="https://img.shields.io/badge/UI-Astryx%200.7.26%20Dashboard-7C4DFF?style=for-the-badge" alt="Astryx UI" />
    <img src="https://img.shields.io/badge/Graph-Graphify%20AST-00E676?style=for-the-badge" alt="Graphify" />
    <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-FFC107?style=for-the-badge" alt="MIT License" /></a>
  </p>
</div>

---

## Ringkasan

**`bip6-nav-rs`** adalah re-arsitektur *clean-room* dari [just-era/amazfit-balance2-nav](https://github.com/just-era/amazfit-balance2-nav) yang dioptimalkan 100% khusus untuk **Amazfit Bip 6** (`390×450` Square AMOLED 2.000 nit, Zepp OS 4.5 / API 4.0+, `deviceSource: 9765120 / 9765121 / 10158337`).

- **Rust Core (`bip6-nav-core`)**: Routing Valhalla (`motor_scooter` bebas tol) + fallback OSRM, parser GPX/KML, parser notifikasi **Google Maps / Waze** (ID/EN), R-Tree road-snapping (`rstar`), Kalman/low-pass heading lock, SQLite **MBTiles 1.3**, renderer peta **`tiny-skia` `390×268` AMOLED `#000000`**, kompresi pure-Rust MIT **`color_quant` 8-bit Indexed PNG**, server `tokio + axum` (`127.0.0.1:8765`), dan kontrak TypeScript otomatis (`ts-rs`).
- **Astryx Web Control Dashboard (`web-dashboard/`)**: Simulator Bip 6 interaktif `390×450`, kontrol layout/tema/kendaraan, tester G-Maps Bridge, & Hazard Alert Rail — disajikan langsung di `GET /ui/`.
- **Dedicated Bip 6 Watch App (`watch-bip6/`)**: QuickJS bytecode `.zpk` eksklusif Bip 6 (`@zeppos/zml` dikunci ketat di **`0.0.43`**), kontrol **2 tombol fisik (`onKey`)**, **Haptic Morse**, **Smart Wake-on-Turn 2000-nit**, **Speaker Cue**, dan **Phone-Free Failover GPS 5-Sat + Kompas**.
- **Thin Hardened Android Shell (`android-shell/`)**: Jetpack Compose tipis, **R8 minify + shrinkResources**, cleartext HTTP dibatasi khusus `127.0.0.1` (`network_security_config.xml`), tanpa hardcoded keystore (env/CI secrets).

> **Catatan Arsitektur Zepp OS:** Karena Zepp OS 4.5 hanya menjalankan bytecode QuickJS (`.bin`) untuk developer pihak ketiga, seluruh logika & rendering berat berada di **Rust Core**, sementara watch app tetap JS ultra-ringan yang tipe datanya di-generate otomatis dari struct Rust (`ts-rs`).

---

## Arsitektur Sistem

```mermaid
flowchart LR
    OSM["OSM / Carto / OpenTopo / Valhalla / OSRM / Overpass"] --> CORE["bip6-nav-core (Rust 2024, #![forbid(unsafe_code)])<br/>R-Tree + Kalman + MBTiles 1.3 + tiny-skia + color_quant 8-bit PNG"]
    CORE --> SRV["Axum Local Server (127.0.0.1:8765)<br/>/nav • /map.png • /route-pack • /tile • /ui/"]
    SRV <--> UI["Astryx Control Dashboard (web-dashboard/)"]
    ANDROID["Thin Android Shell (Compose + R8 + G-Maps Bridge)"] <-->|"JNI / Loopback HTTP"| CORE
    SRV <--> SIDE["Zepp Side Service (@zeppos/zml 0.0.43)"]
    SIDE <-->|"BLE 5.2 (5.8-7.6 KB PNG + 411 B RoutePack)"| BIP6["Amazfit Bip 6 (390×450 • Zepp OS 4.5)<br/>onKey 2-Btn • Haptic Morse • GPS+Compass Failover"]
```

---

## Benchmark & Audit Terverifikasi

| Metrik | Hasil Terukur (`bip6-nav-rs`) |
| :--- | :--- |
| **Ukuran PNG Peta BLE (`390×268`, 8-bit Indexed, 48 warna)** | **`5,970 B` (`5.8 KB`)** via HTTP / **`7,793 B` (`7.6 KB`)** via CLI *(vs ~60–120 KB di repo asli — **8–15× lebih kecil**)* |
| **Waktu Render Frame (Rust Release)** | **`10.2–10.56 ms / frame`** |
| **Offline `RoutePack` (Phone-Free Failover)** | **`411 bytes`** *(budget `<= 8,192 B`)* |
| **Ukuran Paket Jam Bip 6 (`dist/bip6-nav-bip6.zpk`)** | **`38,873 bytes` (`38 KB`)**, `0` integrity contradictions (`rea inspect-artifact`) |
| **Binary Hardening (`bip6-nav-core` ELF x86_64)** | **`PIE: enabled` · `NX: enabled` · `Full RELRO: enabled` · `stripped: enabled` · `rpath/runpath: disabled`** |
| **Kualitas Rust Core** | `cargo fmt` OK · `clippy --all-targets -D warnings` OK · `cargo test` OK · `unsafe` = `0` · **8/8 `rust-anything` spec cases PASS** |
| **Knowledge Graph (Graphify AST)** | Lihat [`graphify-out/GRAPH_REPORT.md`](graphify-out/GRAPH_REPORT.md) & [`graphify-out/graph.html`](graphify-out/graph.html) |

---

## 8 Fitur "OVERPOWERED" Khusus Amazfit Bip 6

| # | Fitur | Implementasi |
| :-: | :--- | :--- |
| **1** | **BLE Turbo Map (8-Bit AMOLED)** | Native `390×268` + `color_quant` NeuQuant 48 warna (`5.8–7.6 KB`) + *dirty-frame skipping*. |
| **2** | **Phone-Free Failover Mode** | `RoutePack` (`<= 8 KB`) disimpan di `@zos/fs`; jika BLE putus `> 10s`, GPS 5-satelit + kompas internal aktif otomatis. |
| **3** | **Kontrol 2 Tombol Fisik** | `@zos/interaction` `onKey`: Atas (Zoom In / tahan: Sync ulang), Bawah (Zoom Out / tahan: toggle Hemat Daya). |
| **4** | **Suara Speaker Jam (Neural ID)** | **11 klip suara Bahasa Indonesia (`id-ID-GadisNeural`, `89.7 KB` total)** di dalam `.zpk` (`assets/raw/*.mp3`), diputar langsung lewat speaker Bip 6 (`@zos/media`) + tombol mute `ID/OFF`. |
| **5** | **Haptic Morse Navigation** | Pola getar unik sinkron dengan suara (`prep_150m`, `turn_left_2x`, `turn_right_1x_long`, `uturn_3x`, `arrive_chime`, `overspeed_pulse`, & `hazard_warn`). |
| **6** | **Sunlight 2000-Nit + Smart Wake-on-Turn** | Cyber-AMOLED Cockpit `#000000` dengan neon glow dinamis (`#00E5FF` / `#00FF88` / `#FF3B30`); redup otomatis di jalan lurus `> 500 m`, terang penuh saat `< 150 m`. |
| **7** | **Motor-ID Hazard Radar (Overpass)** | Parser OSM Overpass untuk perlintasan rel (`REL`), SPBU (`SPBU`), kamera kecepatan (`CAM`), & tikungan tajam (`TIK`) dalam pill berwarna. |
| **8** | **Dual-Engine G-Maps (Android 15/16) + Watch-Face Mirror** | Ekstraksi jarak asli `ProgressStyle` (`progressSegments[0].length - progress`), filter anti-jitter & anti-fake `"Arriving"`, auto-pickup/clear, plus opsi mirror notifikasi anti-badai getar (terinspirasi [fathahnoor/amazfit-nav](https://github.com/fathahnoor/amazfit-nav)). |

---

## Cara Pasang (1-Klik Tanpa Termux!)

| Komponen | Link Download / Scan |
| :--- | :--- |
| **📱 Android APK (Embedded Rust JNI `.so`)** | **[Download `bip6-nav-rs.apk` (Releases)](https://github.com/ihsanBDA/bip6-nav-rs/releases/latest)** |
| **⌚ Amazfit Bip 6 Watch App (`.zpk`)** | **[Download `bip6-nav-bip6.zpk`](dist/bip6-nav-bip6.zpk)** |

<p align="center">
  <img src="dist/qr-bip6.png" alt="Scan QR di Zepp Developer Mode untuk install Bip6 Nav RS di Amazfit Bip 6" width="220" /><br />
  <sub>Scan QR ini di <strong>Zepp App → Profil → Amazfit Bip 6 → Developer Mode → Scan</strong></sub>
</p>

1. **Install APK** di HP Android (`bip6-nav-rs.apk` dari Releases). Buka app, izinkan **Lokasi** & **Notifikasi**, lalu tekan **Anti Kill Baterai**. *(Rust server `127.0.0.1:8765` langsung nyala otomatis di dalam APK!)*
2. **Pasang di Jam Bip 6**: Aktifkan Developer Mode di Zepp App (**Profil → Pengaturan → Tentang → ketuk logo Zepp 7×**), lalu scan QR di atas.
3. **Mulai Navigasi**: Cari tujuan di **Bip6 Nav RS** (HP) → ketuk hasil → buka **Bip6 Nav RS** di jam Bip 6. *(Opsional: aktifkan **G-Maps Bridge** untuk live traffic Google Maps/Waze.)*

---

## Quick Start (Developer)

### 1. Jalankan Rust Server + Astryx Control Dashboard
```bash
cargo build --release --manifest-path bip6-nav-core/Cargo.toml
npm --prefix web-dashboard install && npm --prefix web-dashboard run build

./bip6-nav-core/target/release/bip6-nav-core serve \
  --bind 127.0.0.1:8765 \
  --mbtiles dist/offline.mbtiles \
  --ui-dir web-dashboard/dist
```
Buka **`http://127.0.0.1:8765/ui/`** di browser.

### 2. Verifikasi Spec-First (`rust-anything`)
```bash
rust-anything spec approve bip6-nav-core
rust-anything spec check bip6-nav-core
```

### 3. Build & Sideload Amazfit Bip 6 (`.zpk`)
Gunakan file jadi [`dist/bip6-nav-bip6.zpk`](dist/bip6-nav-bip6.zpk) lewat **Zepp App → Developer Mode**, atau build ulang:
```bash
cd watch-bip6
npm install   # @zeppos/zml pinned at 0.0.43 (WAJIB)
zeus build
python3 scripts/build-zpk.py
```

### 4. Android Companion APK (CI/CD)
Workflow [`.github/workflows/build-apk.yml`](.github/workflows/build-apk.yml) otomatis melakukan cross-compile `libbip6_nav_core.so` (`arm64-v8a` & `armeabi-v7a`) via `cargo-ndk` dan membangun release APK ter-minify R8 dengan signing dari GitHub Secrets (`ANDROID_KEYSTORE_*`).

---

## Dokumentasi & Bukti

- Master Plan: [`PLAN.md`](PLAN.md)
- Architecture Decision Records: [`DECISIONS.md`](DECISIONS.md)
- Risk Register: [`RISKS.md`](RISKS.md)
- Spec Core Engine: [`bip6-nav-core/spec/SPEC.md`](bip6-nav-core/spec/SPEC.md)
- Graphify Knowledge Graph: [`graphify-out/GRAPH_REPORT.md`](graphify-out/GRAPH_REPORT.md) · [`graphify-out/graph.html`](graphify-out/graph.html)
- Audit REA v7.1.0: [`docs/evidence/`](docs/evidence/)

---

## Lisensi

Dirilis di bawah lisensi [MIT](LICENSE). Kredit upstream & data terbuka: [OpenStreetMap](https://www.openstreetmap.org/), [Valhalla](https://valhalla.github.io/valhalla/), [OSRM](http://project-osrm.org/), [Photon](https://photon.komoot.io/), dan [just-era/amazfit-balance2-nav](https://github.com/just-era/amazfit-balance2-nav).
