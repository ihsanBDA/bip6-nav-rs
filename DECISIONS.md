# Architecture Decision Records (ADR) — bip6-nav-rs

---

## ADR-001: Hybrid Rust Core + QuickJS Watch Runtime (Tidak Memaksa Rust di Jam)
- **Konteks:** User meminta rebuild penuh dengan Rust untuk Amazfit Bip 6.
- **Bukti:** `rea inspect-artifact` pada `amazfit-nav-bip-6.zpk` menemukan `device.zip` berisi **`app.bin` (`25,780 B`)** dan **`page/index.bin` (`21,523 B`)** (bytecode QuickJS). `rust-anything analyze` pada `watch-zepp/` mengonfirmasi ketergantungan eksklusif pada `@zeppos/zml` dan `@zos/*`. Zepp OS 4.5 tidak menyediakan SDK C/Rust/Wasm pihak ketiga.
- **Keputusan:** **90% engine logika & rendering ditulis 100% di Rust (`bip6-nav-core`)**; Android menjadi *thin Kotlin shell*; watch app Bip 6 tetap TypeScript/JS super ramping yang schema-nya di-generate dari struct Rust (`ts-rs`).
- **Konsekuensi:** Kecepatan, keamanan memori, dan kemampuan CLI/test penuh di Rust tetap tercapai tanpa melanggar batasan runtime Zepp OS.

---

## ADR-002: Clean-Room Spec-First via `rust-anything` (Bukan Translasi 1:1 Kotlin)
- **Konteks:** Menentukan cara migrasi logika `android-companion/` (`3,155` baris Kotlin).
- **Bukti:** `rust-anything analyze --lang kotlin --whole-app` memblokir translasi otomatis (`android.Manifest`), serta mendeteksi `14` risiko UTF-8 string slicing dan `56` null-reference risks, sementara **Graphify** mengungkap `MainActivity` sebagai God Object (`78 edges`, cohesion `0.08`).
- **Keputusan:** Gunakan alur **spec-first `rust-anything new`** (`bip6-nav-core/spec/SPEC.md` + approved cases + `spec check`). Untuk bridge Android, gunakan `--profile android` / UniFFI.
- **Konsekuensi:** Arsitektur jauh lebih modular, bebas bug UTF-8 string boundary, dan seluruh perilaku kritis dibuktikan oleh test case yang di-approve user.

---

## ADR-003: Native Viewport `390×268` + Pure-Rust `color_quant` 8-bit Indexed PNG
- **Konteks:** Repo asli me-render `360×360` ARGB_8888 PNG (`60–120 KB`), menyebabkan *aspect-ratio stretch* di layar kotak Bip 6 (`390×450`) dan latensi BLE tinggi.
- **Keputusan:** Render native `390×268` px (atau `390×450` mode overlay) dengan `tiny-skia` + kuantisasi warna adaptif pure-Rust MIT **`color_quant` (NeuQuant 48 warna)** + `png` `Compression::Best` (menggantikan GPL `libimagequant` agar lisensi tetap MIT dan cross-compile Android tanpa C dependency) + *dirty-frame skipping*.
- **Konsekuensi:** Transfer BLE 3–6× lebih cepat, nol ketergantungan C tambahan, dan teks/garis jalan jauh lebih tajam pada layar 1.97" 302 PPI.

---

## ADR-004: SQLite MBTiles 1.3 Menggantikan Ribuan File PNG Lepas
- **Konteks:** Repo asli menyimpan offline tiles sebagai `filesDir/offline_tiles/{z}/{x}/{y}.png`.
- **Keputusan:** Gunakan **MBTiles 1.3** berbasis SQLite (`rusqlite` bundled).
- **Konsekuensi:** I/O flash storage jauh lebih cepat, satu file portable untuk pre-bake/backup kota, mudah dibersihkan tanpa orphan files.

---

## ADR-005: Pin Permanen `@zeppos/zml` di Versi `0.0.43`
- **Konteks:** Dokumentasi upstream mencatat bug upstream compiler `qjsc` pada `@zeppos/zml` `0.0.50`.
- **Keputusan:** Kunci `"@zeppos/zml": "0.0.43"` di `watch-bip6/package.json` dan CI workflow.
- **Konsekuensi:** Menghindari kegagalan build bytecode `.bin` yang sulit di-debug.

---

## ADR-006: Hardening Keamanan Android (Perbaikan Temuan REA)
- **Konteks:** Audit terhadap repo asli & APK menemukan: (a) `dev-signing.jks` + password `amazfitnav2026` ter-commit di git, (b) `android:usesCleartextTraffic="true"` aktif secara global, (c) `isMinifyEnabled = false` (`classes.dex` membengkak `10.39 MB`).
- **Keputusan:** Signing key disimpan di environment/CI secrets (tidak pernah di-commit), cleartext dibatasi khusus `127.0.0.1` via `network_security_config.xml`, dan aktifkan R8/ProGuard minify untuk build release.
- **Konsekuensi:** APK lebih kecil, aman, dan memenuhi standar rilis produksi.

---

## ADR-007: Astryx Design System untuk Web Control Dashboard (`GET /ui`)
- **Konteks:** User meminta memanfaatkan seluruh ekosistem tool termasuk Astryx.
- **Keputusan:** Gunakan template Astryx `dashboard` (atau `dashboard-alert-rail`) untuk antarmuka kontrol lokal (`GET /ui`) yang berfungsi sebagai GPX route planner, MBTiles manager, telemetry monitor, dan **simulator preview layar Bip 6 `390×450`**.
- **Konsekuensi:** UI kontrol konsisten dan modern tanpa merancang komponen dashboard dari nol.

---

## ADR-008: Post-Build Verification Menggunakan REA v7.1.0
- **Konteks:** Memastikan artefak rilis kita benar-benar memenuhi target keamanan dan ukuran.
- **Keputusan:** Tambahkan gate rilis pada Fase 6 menggunakan `rea inspect-artifact`, `rea inspect-binary-hardening`, `rea analyze-javascript-application`, dan `rea audit-release-exposure` pada artefak hasil build `bip6-nav-rs`.
- **Konsekuensi:** Setiap klaim keamanan/ukuran/integritas pada rilis didukung bukti hash dan inspeksi statis.

---

## ADR-009: Registrasi MCP Terpusat (`claude-mem`, `rea`, `rust-anything`, `graphify`)
- **Konteks:** User meminta mengaktifkan seluruh MCP opsional.
- **Keputusan:** Cadangkan `/root/.gemini/antigravity/mcp_config.json` ke `.bak-20261226`, lalu daftarkan `rea`, `rust-anything`, dan `graphify` sambil menjaga `claude-mem` tetap utuh.
- **Konsekuensi:** Pada restart Antigravity berikutnya, seluruh 4 MCP server langsung aktif secara native.
