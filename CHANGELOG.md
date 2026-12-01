# CHANGELOG

Format: [Keep a Changelog](https://keepachangelog.com/id-ID/1.1.0/); versi semantik.

## [0.1.5] - 2026-12-02

### Rilis Windows pertama + studio, i18n, katalog, MCP
- **Exe tunggal**: `dist/pitipiwpiw-0.1.5-win-x64.exe` + `.sha256`; `windows_subsystem = "windows"` (tanpa jendela konsol saat rilis), judul `PITIPIWPIW`, ukuran awal 420×560 sebelum morph.
- **Studio**: tombol `Buka Studio` melepas clip pill (mode studio 480×640, top-center); `Kembali ke Gundukan` meng-clip ulang ke pill. Region kini diskalakan DPI (`GetDpiForWindow`) dan cache region di-reset saat `detach` — tanpa itu pill kembali tanpa clip dan tombol studio tak bisa diklik di layar 125%.
- **Dua bahasa** (`bahasa.rs`): Indonesia/Inggris untuk seluruh teks UI, toggle `ID`/`EN`, pilihan disimpan di `gundukan.json` (`bahasa`).
- **Katalog read-only** (`katalog.rs`): memindai skills (`%APPDATA%\Pitipiwpiw\skills`, `~/.omp/agent/managed-skills`, `~/.agents/skills`, frontmatter `name`/`description`) dan plugin (`%APPDATA%\Pitipiwpiw\plugins\*/plugin.json`); UI menampilkan daftar + jumlah.
- **Klien MCP stdio** (`mcp.rs`): konfigurasi `%APPDATA%\Pitipiwpiw\mcp.json` (`nama`, `perintah`, `args`), handshake `initialize` → `notifications/initialized` → `tools/list`, watchdog 10 detik; panel UI menyimpan dan menguji sambungan per server, menampilkan jumlah tool.
- **Alamat layanan** (dari 0.1.5 sebelumnya): `--pintu-url`/`--kandang-url` > `gundukan.json` > bawaan, validasi loopback fail-closed, panel UI + tombol simpan.
- **Mode Tembus** auto-pulih 10 detik; status tetap bisa dibaca; teks status mengikuti bahasa.
- Dokumentasi: README Indonesia + `README.en.md`, CHANGELOG, `TODO.md`, fakta disk/test diselaraskan.
- Test **39**: gateway 14, alamat 6, prefs 6, denyut 4, overlay 2, katalog 3, mcp 3, bahasa 1.

## [0.1.4] - 2026-12-02

### Finishing rilis — Mode Tempel hidup, CI, aksesibilitas
- `main.rs`: tombol "Mode Tempel" berhenti jadi no-op — memanggil `overlay::toggle_always_on_top(&window.window)` dan label berganti `Lepas Tempel`/`Mode Tempel`; diuji langsung di app (klik dua arah, proses tetap hidup, AX membaca label berubah)
- `main.rs`: status awal `mata terpejam…` (typo `matahun` dihapus); titik status jadi dekoratif `aria-hidden` — status dibaca dari teks `{health}` (WCAG 1.4.1)
- `main.rs`/`gateway.rs`: gagal kirim keputusan tidak lagi membuang approval — `DecisionError::masih_berlaku()` memisahkan status final (409 `SudahDiputuskan`/`TempoHabis` → tutup) dari gagal sementara (jaringan/5xx → popup kembali, tanpa menunggu polling 5 dtk)
- `app/Cargo.toml`: versi crate `0.1.0` → `0.1.4` selaras README/CHANGELOG
- `.github/workflows/ci.yml`: fmt + clippy `-D warnings` + test di `windows-latest`, toolchain dari `rust-toolchain.toml` (1.96.0)
- Test **21/21**; clippy `--all-targets -D warnings` dan fmt PASS

### Pengerasan keamanan, performa, dan data lokal (audit 8 dimensi)
- `gateway.rs`: guard origin pindah ke satu fungsi `assert_loopback_url` dipakai `KandangClient` **dan** `GatewayClient` (sebelumnya klien Pintu tanpa guard); IPv6 `[::1]` diterima lewat `IpAddr::is_loopback` (bug: allowlist lama menolak `[::1]`); `health()` ikut dijaga; `invoke_tool` menolak nama di luar satu segmen (`is_valid_tool_name`) — menutup dot-segment/`?`/`#` ke endpoint lain di origin loopback
- `main.rs`: keputusan approval kini terikat ke `(id, bool)` sehingga polling 5 dtk tidak bisa menukar item yang disetujui (TOCTOU); `Approval::from_json` menolak id invalid dan polling memilih entri valid pertama (`find_map`), tidak lagi memunculkan popup macet
- `overlay.rs`: satu `region_geometri()` + `terapkan_region()` menggantikan tiga jalur `CreateRoundRectRgn`; cache `(HWND, tinggi)` menghentikan `SetWindowRgn` 2×/detik saat tinggi tidak berubah; dead code `set_pill_region` dihapus
- `prefs.rs`/`denyut.rs`: satu `data_dir()` (`PITIPIWPIW_DATA_DIR` → `%APPDATA%\Pitipiwpiw` → temp, bukan CWD); simpan prefs atomik (`.tmp` + rename)
- `main.rs`: satu `KandangClient` untuk seluruh umur coroutine (bukan `Client::build` tiap 5 dtk); token dibaca sekali; `connect_timeout` 2 dtk di kedua klien
- `.gitignore`: `*.jsonl` (denyut.jsonl) dan `d57-skeleton-backup.tar.gz`
- Test **21/21**; gates check/clippy `--all-targets -D warnings`/fmt PASS

### E3 Denyut v0 (2a2e92e) — feedback loop personalisasi on-device
- `app/src/denyut.rs`: `Sinyal::{Klik, Dismiss, StopAsking}` (snake_case di disk, pola Memo), `EventDenyut` JSONL append-only `%APPDATA%\Pitipiwpiw\denyut.jsonl` (epoch detik, kategori, konteks tanpa secrets); `catat`/`baca_semua` no-panic
- Wiring `main.rs`: klik pill → `Klik`/`cek_napas`; tombol `Boleh` → `Klik`/`izin_dulu`+hash approval; `Jangan` → `Dismiss`/`izin_dulu`+hash (ADR 0003 §3)
- `StopAsking` tersedia di enum, belum terikat UI (E4/E5 konsumen)
- Test 13/13 (4 baru: event serde roundtrip, sinyal snake_case, tahan baris rusak, file absen); gates check/clippy -D warnings/fmt PASS
- Docs: todo.md E3 tuntas, prd FR-11, specs §6.3a, criteria G2 13 test

## [0.1.3] - 2026-12-01

### E-vis tahap 3 — opsi fullscreen "tetap di atas" (4f70888) — E-VIS TUNTAS
- `prefs.rs`: field `fullscreen_stay` (default false = sembunyi; `#[serde(default)]` kompatibel JSON lama)
- Checkbox "tetap di atas saat fullscreen" di jendela utama; gate Cek Napas kini `fullscreen_active() && !prefs.fullscreen_stay`
- Test 9/9 (roundtrip + default + JSON lama); gates check/clippy/fmt PASS
- Docs: README v0.1.3, criteria G2, _index fase E, specs §6.2b, todo

### E-vis tahap 2 — opsi user mode idle (c98daa3)
- `prefs.rs` `GundukanPrefs`: persist lokal `%APPDATA%\Pitipiwpiw\gundukan.json` (on-device murni, ADR 0003 §3.3); file rusak/absen = default Clock, no-panic
- Checkbox "gundukan nyamar sampai di-hover" di jendela utama: toggle Clock↔StripInvis → `set_idle_mode` + save; mode tersimpan diterapkan saat attach
- Gates: check 0 warn, clippy -D warnings, test 8/8 (3 test prefs baru), fmt PASS

### E-vis tahap 1 — hidden until hover (ea57153 + 054af20)
- `IdleMode::{Clock, StripInvis}` (default Clock) + `RegionMode::{Full, Peek, Invis}` strip 2px di overlay.rs; thread `spawn_hover` poll 150ms (masuk→Full, keluar→Invis; gate fullscreen; popup Waiting aman)
- `set_visible`/`set_pill_visible(hwnd,visible,mode)`/`sync_pill_dengan_main(hwnd,mode)` mode-aware — Cek Napas tidak menimpa Invis
- Setter publik `GundukanState::set_idle_mode(mode)` + stub non-windows

### E2 Izin Dulu popup (16c3df9)
- Popup approval satu-window: morph pill 320×48 ↔ 320×168 (`set_pill_morph`), `ApprovalPopup` (design.md §5.7: IZIN DULU, target, aksi, hash 8-char, tombol Boleh/Jangan)
- `Gundukan::detach` — undo morf E1 urut: region → EX flags → decorations/size → posisi
- Klik pill = restore penuh (`set_minimized(false)` + `set_focus`); sinkron visibility pill ⇔ window main (poll 500ms)
- Coroutine polling Kandang terpisah (5s); tanpa token = "kandang terkunci" (no-panic)
- `DecisionError{SudahDiputuskan,TempoHabis,Lain}` dari HTTP 409 → pesan persona + unit test
- `GundukanFase` signal (Idle|Working|Waiting|Done|Error) — bukan FFI
- Keputusan arsitektur: window pill terpisah DITUNDA (fallback satu-window); risiko popup terikat cycle hidup window utama
- Gates: check, clippy -D warnings, test 5/5, fmt, run 15s no-panic

### Kontrak ADR 0002 di klien (ebc4b5a)
- `GatewayClient` mengirim header aktor `x-duct-actor` pada semua request ke Pintu Pipipiw (:42617)
- `KandangClient`: autentikasi Bearer + endpoint approvals (`GET /api/status`, `POST /api/approvals/{id}/approve|deny`) + `assert_loopback` (tolak host non-loopback)
- 3 test kontrak klien lulus

### E1 Gundukan Mini (ebc4b5a)
- Jendela utama morph jadi pill 320×48 (Gundukan): hit-test klik, heartbeat always-on-top, gate fullscreen, stub non-Windows
- Catatan: pill masih berupa morf jendela utama; pill terpisah via `DesktopService::new_window` menyusul di E2

### ADR 0004 (ecdeb02)
- Kontrak implementasi per fase E: mekanisme yang diambil dari DUCT & DhaherOS (header aktor, polling status, state machine pill, personalisasi Denyut, Wawasan)

### Rebrand penuh ke identitas PITIPIWPIW (2026-11-28)
- Identitas resmi proyek kini **PITIPIWPIW**, kosakata sumber kebenaran di `docs/persona.md`
- Tabel pemetaan istilah diberlakukan di semua docs: **Pipipiw Core** (mesin agent), **Pintu Pipipiw** (gateway REST `:42617`), **Kandang** (control plane), **Pipa** (hub konektor), **Mode Tempel**, **Mode Tembus**, **Izin Dulu**, **Aturan Main**, **Buku Harian**, **Cek Napas**
- Root manifests ditulis ulang (README, AGENTS, CLAUDE, SOUL, CHANGELOG, TODO) — semua nama eksternal dihapus dari docs user-facing
- Fitur jendela kini punya nama persona: Mode Tempel (overlay always-on-top), Mode Tembus (click-through), Izin Dulu (approval human-in-loop, tombol "Boleh"/"Jangan")
- Kode di `runtime/` (checkout upstream, pin v0.9.0) tidak tersentuh; namanya tidak lagi disebut di docs user-facing (sebut "Pipipiw Core")

### Phase D (target)
- Skeleton: gateway.rs, overlay.rs, theme.rs (app); self_rag.rs, fusion.rs, routing_strategy.rs, mcp_server.rs (runtime)
- Gates G1-G8 eksekusi penuh

## [0.1.0] - 2026-11-27

### Added — Foundation (Phase A)
- Workspace root `Cargo.toml` (members=["app"], exclude=["runtime"], release lto=thin + strip)
- `rust-toolchain.toml` pin 1.96.0 (clippy + rustfmt) — auto-install 1.96.0-msvc terverifikasi
- `.gitignore`, `.vscode/settings.json`
- Pipipiw Core v0.9.0 sparse checkout di `runtime/` (127 MB; mode `--no-cone` exclude-heavy: demo/www/site/docs-book/research/spikes/perf)
- `cargo check -p <crate inti>` (memory, providers, runtime) — **PASS** (10m 54s, 0 error; 3 warnings dead-code upstream di allow-list)
- App skeleton: `app/Cargo.toml` (dioxus 0.7.5 desktop, reqwest, tokio), `app/src/main.rs`, `app/dioxus.toml` (420×320), `app/assets/icon.png` (placeholder)

### Added — Dokumentasi (Phase B, 14 docs Bahasa Indonesia)
- docs/: soul.md, prd.md, architecture.md, specs.md, design.md, criteria.md, agents.md, blueprint.md, graph.md, structure.md, _index.md
- docs/adr/0001-pemisahan-jendela-inti.md
- docs/runbooks/: deploy-windows.md, debug-memory.md

### Added — Root Manifests (Phase C)
- README.md, AGENTS.md (copy docs/agents.md), CLAUDE.md, SOUL.md (copy docs/soul.md), CHANGELOG.md (file ini), TODO.md (copy docs/todo.md)

### Keputusan
- Dioxus 0.7.5 dari crates.io (bukan fork; main = 0.8.0-alpha.4 terlalu baru)
- Pin v0.9.0, clone upstream read-only (fork push = non-goal)
- Nested independent workspaces (ADR 0001)
- Sparse `--no-cone` exclude-heavy (cone include = whack-a-mole member list)
- Root manifests pakai copy (Windows symlink butuh admin)

### Catatan Lingkungan
- Disk C: kritis (~1.5 GB). npm-cache dibersihkan (+538 MB); cargo registry cache di-trim (456→408 MB). dx-target sempat terhapus auto-cleaner user — bukan error, rebuild.

## Unreleased

### ADR 0006 — Ekspansi Autonomy (usulan, menunggu owner)
- Riset 3 jalur: gap analysis runtime vendored + pola self-writing skills eksternal + pola delegation/recall/compaction/self-modify.
- ADR 0006: 6 mekanisme F1-F6 (self-skills, recall 3 jalur, kompaksi sadar, delegasi sub-agent, self-modify personality, self-eval) dengan gate keamanan (skill self-authored = untrusted, Izin Dulu tetap pintu, drift guard ledger).
- specs.md v1.2: section 8 Autonomy Contracts (F1-F6) + acceptance criteria per fase.
- todo.md: Phase F baru (urutan F6 → F1 → F3 → F2 → F5 → F4).
- Tidak ada kode — kontrak dulu, konsisten aturan proyek.

## 2026-12-01 — ADR 0006 diterima + referensi Oyenza
- ADR 0006 (ekspansi autonomy F1-F6): status Usulan → **Diterima** (owner). Build strategy Phase F: CI-only sampai disk lega (konsisten keputusan D5-D7).
- specs.md §6.2b baru: kontrak E-visual pola Oyenza (hidden-until-hover `PILL_STRIP_INVIS`, drag top-edge + persist, fullscreen stay/hide) — referensi studio.oyenza.com, native Rust MIT.
- todo.md: item E-vis (Pola Oyenza) ditambahkan di Phase E; F6 = fase pertama Phase F.

## 2026-12-01 — E-vis tahap 1: hidden-until-hover terkomit
- overlay.rs: `IdleMode::{Clock, StripInvis}` (default Clock), `RegionMode::Invis` strip 2px, thread `spawn_hover` poll 150ms (masuk → full pill, keluar → strip invis). Gate fullscreen; popup Waiting aman.
- `set_pill_visible(hwnd, visible, mode)` + `sync_pill_dengan_main(hwnd, mode)` mode-aware: Cek Napas/fullscreen tidak menimpa strip invis dengan Peek.
- Gates: check, clippy -D warnings, test 5/5, fmt PASS. Catatan disk: dx-target dihapus sementara (C: penuh 100% saat test pertama); registry src cargo dibersihkan.
- Tambahan: `GundukanState::set_idle_mode(mode)` publik — UI/konfigurasi bisa memilih Clock↔StripInvis; region instan mengikuti mode saat pill tersembunyi.
