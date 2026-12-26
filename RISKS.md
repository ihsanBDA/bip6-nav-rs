# Risk Register & Mitigations — bip6-nav-rs

| ID | Risiko | Severity | Probabilitas | Bukti / Sumber | Mitigasi |
| :--- | :--- | :---: | :---: | :--- | :--- |
| **R-01** | Bug compiler `qjsc` Zepp OS pada `@zeppos/zml` ≥ `0.0.50` | Tinggi | Tinggi | Upstream `README.md` | Pin permanen `"@zeppos/zml": "0.0.43"` di `watch-bip6/package.json` dan tambahkan check di CI. |
| **R-02** | UTF-8 String Slicing panic di Rust saat memotong nama jalan/tempat non-ASCII | Tinggi | Sedang | `rust-anything-kotlin.md` (`14` titik) | Gunakan `.chars().take(n)` / crate `unicode-segmentation`; tambahkan spec cases Unicode (`Jl. Sudirman`, aksen, emoji). |
| **R-03** | Rate-limit / blokir tile server OSM (`HTTP 403/418/429`) | Tinggi | Tinggi | `NavMapRenderer.kt` (`osmBlockedUntilMs`) | `User-Agent` valid, circuit-breaker + exponential backoff, fallback CartoDB/OpenTopoMap, dan prioritas baca MBTiles lokal. |
| **R-04** | Android aggressive background kill (Xiaomi/HyperOS, Oppo, Samsung) | Tinggi | Tinggi | Karakteristik OS Android | `NavForegroundService` (`location` FGS type), onboarding matikan Battery Optimization untuk Bip6 Nav & Zepp App, plus Failover GPS di Bip 6. |
| **R-05** | Toolchain Android/NDK & Zeus CLI belum terpasang di host ini | Sedang | Tinggi | `rust-anything doctor` | Gunakan host ini untuk seluruh dev/test Rust Core (`cargo test`, `spec check`, CLI) dan pakai **GitHub Actions CI** untuk build `.apk` & `.zpk`. |
| **R-06** | Global `usesCleartextTraffic="true"` & hardcoded keystore terulang dari repo asli | Tinggi | Sedang | `AndroidManifest.xml` & `build.gradle.kts` | Gunakan `network_security_config.xml` (khusus `127.0.0.1`), signing secrets di CI/env, aktifkan R8 minify. |
| **R-07** | Peta berputar acak (*heading jitter*) saat berhenti di lampu merah | Sedang | Tinggi | Keterbatasan GPS murni | Kalman / Low-Pass Heading Filter di `bip6-spatial` yang mengunci bearing saat kecepatan `< 3 km/j`. |
| **R-08** | Baterai Bip 6 cepat habis jika layar terang terus + polling BLE agresif | Sedang | Sedang | Kapasitas baterai `340 mAh` | Tema `#000000` AMOLED, adaptive polling (`800 ms` dekat belokan, `2.5–3 s` lurus), *Smart Wake-on-Turn*, dan toggle mode *Turn-Only*. |
| **R-09** | `rea inspect-android-package` belum bisa dekompilasi Java tanpa JADX | Rendah | Rendah | `rea doctor` (`REA_JADX_MCP_JAR` kosong) | Tidak memblokir karena source repo penuh tersedia; tetap gunakan `rea inspect-artifact` & `inspect-apk-signature` pada APK. |
| **R-10** | Bug/regression saat build APK atau perubahan API Zepp OS 4.5 | Sedang | Sedang | Ketiadaan unit fisik saat dev | Simulasi via `bip6-cli gpx-replay` + Astryx Bip 6 preview (`390×450`) + `zeus preview` sebelum uji jalan nyata. |
