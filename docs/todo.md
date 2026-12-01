# TODO — PITIPIWPIW

Status board hidup. Sinkron dengan docs/criteria.md (gates) dan blueprint.md (fase). Nama mengikuti docs/persona.md.

## Publikasi (2026-11-30)
- [x] GitLab: https://gitlab.com/mulkymalikuldhr/pitipiwpiw (public, topics terpasang)
- [x] Codeberg: https://codeberg.org/mulkymalikuldhr/pitipiwpiw (public, topics terpasang, remote default)
- [x] GitHub: DILEWATI — keputusan owner; semua 4 PAT mengembalikan 401 (token invalid/expired)
- [ ] Verifikasi visual E2 (konfirmasi owner — gate disepakati)

## Phase C — Root Manifests
- [x] README.md
- [x] AGENTS.md (copy docs/agents.md)
- [x] CLAUDE.md
- [x] SOUL.md (copy docs/soul.md)
- [x] CHANGELOG.md
- [x] TODO.md (file ini)

## Identitas & Integrasi (ADR 0002)
- [x] docs/adr/0002-pitipiwpiw-identity-integration.md
- [x] Plesetan nama eksternal di ADR 0001, runbooks, _index, todo, blueprint
- [x] `PipaClient` set `x-duct-actor: human:owner` di semua request (kontrak ADR 0002 §3.1) — semua request GatewayClient lewat satu `req()` berheader; test konstanta di G2
- [x] `KandangClient` Bearer token (env `KANDANG_HUB_TOKEN`) untuk `/api` kecuali `/api/health` — endpoint approvals pending/approve/deny siap untuk E2
- [x] Semua server tolak origin non-loopback (test origin ditolak) — sisi klien fail-closed: `assert_loopback` + 2 test
- [ ] Overlay jadi fitur **Izin Dulu** popup (tombol `Boleh` / `Jangan`) — lihat ADR 0002 §5

## Phase D — Code Skeletons
- [x] D1 `app/src/main.rs` — jendela utama + health check loop (klik Mode Tempel menyusul E1) — **tuntas 2026-12-02**: tombol pill toggle topmost (`toggle_always_on_top`), diverifikasi langsung di app
- [x] D2 `app/src/gateway.rs` — typed REST client → Pintu Pipipiw :42617 (specs.md §6.1)
- [x] D3 `app/src/overlay.rs` — Mode Tempel/Mode Tembus via Win32 FFI (rwh_05; lihat ADR 0003 §2 untuk arah refactor E1)
- [x] D4 `app/src/theme.rs` — design tokens → design.md §2
- [ ] D5 `runtime/.../self_rag.rs` + unit test → specs.md §6.4 (internal vendored) — skeleton + 8 test tertulis, **terkomit** di git runtime internal (branch `feat/d5-d7-skeletons`, `e24428c41`); **verifikasi lokal MUSTAHIL** (disk C: <5GB bebas — ENOSPC 3× terbukti termasuk profil diet debug=0); jalur: **CI GitLab Windows runner** atau build manual saat disk ≥5GB (brief: `docs/runbooks/brief-d57-deferred.md`)
- [ ] D6 `runtime/.../{fusion,routing_strategy}.rs` → specs.md §6.5 — skeleton + 5+5 test tertulis, terkomit sama dengan D5; **verifikasi CI-only**
- [ ] D7 `runtime/.../mcp_server.rs` — tetap sebagai endpoint internal Pintu Pipipiw, bukan produk user-facing (ADR 0002 §5) → specs.md §6.6 — skeleton tertulis, terkomit sama dengan D5; **compile check CI-only**

## Phase F — Autonomy Expansion (ADR 0006, kontrak specs.md §8)

Urutan: F6 dulu (prasyarat semua), lalu F1 → F3 → F2 → F5 → F4. Semua skeleton di runtime vendored; verifikasi build CI-only sampai disk lega (keputusan D5-D7). Brief: `docs/runbooks/brief-autonomy-expansion.md`.

- [ ] F6 Self-eval gate: live mode eval runner + `Verdict{Pass,Fail,Inconclusive}`; agent panggil sebelum klaim selesai (specs.md §8.1) — DITUNDA sementara, pivot fokus ke E-vis (Pola Oyenza, keputusan owner 2026-12-01); titik masuk siap: `runtime/crates/zeroclaw-eval/src/runner.rs:24` bail live mode, branch `feat/d5-d7-skeletons`
- [ ] F1 Self-writing skills: gate 2-eksekusi + evidence quote; delta-only komit; untrusted scope; lifecycle draft→validated→promoted→deprecated (specs.md §8.2)
- [ ] F3 Kompaksi sadar: masking dulu → threshold soft → LLM summary keep-first/keep-last; invariant preamble+Izin Dulu tak terkompasi; telemetri ke Gundukan (specs.md §8.3)
- [ ] F2 Memory recall 3 jalur: blok inti in-context / just-in-time read / search sebelum model call; scoping agent_id+run_id (specs.md §8.4)
- [ ] F5 Self-modify personality: ledger decision 5 field; append beratributi otomatis, rewrite = Izin Dulu; patch git bisa di-diff; drift guard (specs.md §8.5)
- [ ] F4 Delegasi sub-agent: star topology, agents-as-tools, definisi deklaratif, satu-file-satu-owner; fan-out/DAG fase lanjutan (specs.md §8.6)

## Phase E — Antarmuka Proaktif & Personalisasi (ADR 0003, kontrak ADR 0004)
- [x] E-vis Pola Oyenza — tahap 1 hidden-until-hover TERKOMIT (2026-12-01): `IdleMode::{Clock,StripInvis}` + `RegionMode::Invis` strip 2px + thread `spawn_hover` di `app/src/overlay.rs`; `set_pill_visible`/`sync_pill_dengan_main` kini mode-aware (Cek Napas tidak menimpa Invis). Default `Clock` (perilaku E1 tetap). Gates: check, clippy -D warnings, test 5/5, fmt PASS. Sisa saat itu: opsi konfigurasi user (tuntas di tahap 2) + fullscreen "tetap di atas" (tuntas di tahap 3); drag top-edge masuk E2b.
- [x] E-vis tahap 3 — opsi fullscreen "tetap di atas" TERKOMIT (2026-12-01, komit 4f70888): `prefs.rs` field `fullscreen_stay` (default false = sembunyi; `#[serde(default)]` kompatibel JSON lama); checkbox "tetap di atas saat fullscreen" di jendela utama; gate Cek Napas kini `fullscreen_active() && !prefs.fullscreen_stay`. Test 9/9 (test roundtrip + default + JSON lama). E-VIS TUNTAS — verifikasi visual via computer use tuntas 2026-12-01 (lihat entri di bawah).
- [x] **Verifikasi visual E1/E2/E-vis via computer use TUNTAS** (2026-12-01, PID 18868, DPI 150%): 
  - E1 morph pill: PASS — window fisik ter-clip region 480x72 px @ (720,0) fisik (SetWindowRgn Full 320x48 logis); klik tengah pill (960,24) → `set_focus` terbukti (focused=true).
  - E-vis strip "nyamar sampai di-hover": PASS — toggle checkbox menulis `%APPDATA%\Pitipiwpiw\gundukan.json` `{"idle_mode":"strip","fullscreen_stay":false}`; setelah minimize, konten pill hilang dari layar (region Invis aktif, konten UI biru y=70 menghilang).
  - Persist prefs: PASS — JSON tertulis tepat setelah toggle.
  - CATATAN bug desain E1↔E2: saat jendela utama minimized (E1 morph: pill==main), pill ikut hilang dari layar (window minimized tak render) sehingga klik-untuk-restore tak punya target; hit-test pakai GetWindowRect yang saat IsIconic membaca rect off-screen. E2b window pill TERPISAH (ADR 0005) adalah solusinya — prasyarat diperkuat bukti ini.
  - Popup Izin Dulu + hover strip live: tidak diuji end-to-end (butuh approval pending dari Kandang; tanpa backend popup tak terpakai).
- [x] E1 Gundukan Mini (2026-11-30): jendela utama morph jadi pill 320x48 top-center — `Gundukan::attach` (style `WS_EX_NOACTIVATE|WS_EX_TOOLWINDOW|WS_EX_TOPMOST`, region SetWindowRgn full/strip-6px, posisi top-center), hit-test thread 100ms edge-detect klik → fokus ulang, heartbeat topmost tiap 2s, gate fullscreen `SHQueryUserNotificationState` di loop Cek Napas. Window pill TERPISAH menyusul di E2. (verifikasi visual tuntas 2026-12-01)
- [x] E2 Izin Dulu popup di gundukan (2026-11-30, komit 16c3df9): popup approval satu-window (morph pill 320×48 ↔ 320×168), tombol `Boleh` / `Jangan` langsung dari pill (ADR 0002 §5 + ADR 0003 §4). Acceptance criteria (kontrak specs.md §6.2a):
  - [x] E2a Restore morf E1: `Gundukan::detach` — undo jendela utama urut region (SetWindowRgn NULL) → style (hapus EX flags) → size/decorations kembali → posisi kembali
  - [ ] E2b Window pill terpisah via `DesktopService::new_window` — DITUNDA per [ADR 0005](./adr/0005-fallback-satu-window-e2.md): fallback satu-window diputuskan (popup = morph pill di window utama); stop-loss: satu spike, cadangan jendela overlay Win32 polos; permanenisasi hanya via ADR baru dengan bukti kegagalan spike
  - [x] E2c Klik pill = restore penuh jendela utama (`set_minimized(false)` + `set_focus`; `set_focus` saja tidak un-minimize)
  - [x] E2d Sinkron visibility pill ⇔ jendela utama (poll 500ms)
  - [x] E2e Polling status Kandang di coroutine `use_coroutine` TERPISAH, interval 5 detik; tanpa token = "kandang terkunci" (no-panic) (ADR 0004 §3.4)
  - [x] E2f Tombol `Boleh`/`Jangan` → `KandangClient::approve/deny`; 409 → `DecisionError{SudahDiputuskan,TempoHabis,Lain}` → pesan persona (bukan error mentah) + unit test parse_409
  - [x] E2g State machine pill `Idle|Working|Waiting|Done|Error` — pemegang kebenaran = signal Dioxus (bukan GundukanState FFI)
  - Gates: check, clippy -D warnings, test 5/5, fmt, run 15s no-panic (verifikasi visual tuntas 2026-12-01 via computer use)
- [x] E3 Denyut v0 (2026-12-01): modul `app/src/denyut.rs` — sinyal `Sinyal::{Klik,Dismiss,StopAsking}` (snake_case di disk, pola Memo), event JSONL append-only `%APPDATA%\Pitipiwpiw\denyut.jsonl` (`EventDenyut{saat,sinyal,kategori,konteks}`, epoch detik, tanpa secrets). Wiring `main.rs`: klik pill→Klik "cek_napas", Boleh→Klik "izin_dulu"+hash, Jangan→Dismiss "izin_dulu"+hash. On-device murni, no-panic (error=diam). Test 13/13 (4 baru: roundtrip, snake_case, tahan baris rusak, file absen). StopAsking belum terikat UI — sinyal tersedia untuk E4/E5. Gates: check, clippy -D warnings, test 13/13, fmt PASS.
- [ ] E4 Smart alarm 3 lapis: quiet hours user → pola statistik jam aktif → gating ringan; epsilon eksplorasi 5%; fullscreen detect `SHQueryUserNotificationState` (ADR 0003 §3.1)
- [ ] E5 Wawasan (/insight): render pola yang dipelajari + tombol edit/reset (legible & correctable) (ADR 0003 §3.2)
- [ ] FR-12 Status live di pill: "N agent jalan, M nunggu izin, K error" + sparkline Cek Napas (ADR 0003 §4)
- [x] Riset lapangan: 7 repo notch/island + 5 sumber personalisasi (Coco arXiv 2611.13457, Lehigh arXiv 2602.04000, Memo docs, Qualcomm, AppBar API MS Learn) → didokumentasikan di ADR 0003

## Gates G1-G8 (criteria.md) — status 2026-11-30
- [x] G3-pre: disk 8.0 GB free (WSL Debian 3.1G + MT5 histori demo 0.7G + cache browser/npm dibersihkan 2026-11-29)
- [x] G1 (app): cargo check -p pitipiwpiw-app PASS — 0 error (fix: raw-window-handle 0.5, dioxus::desktop::tao; skill dioxus07-hwnd-rwh05)
- [x] G2 (app): cargo test -p pitipiwpiw-app PASS — 3 test kontrak (gateway.rs: loopback diterima, loopback non-loopback ditolak, konstanta header aktor); kasus 7 ADR 0004 menyusul di fase G2 berikutnya
- [x] G3-post: disk 3.6 GB setelah purge dx-target; kini 8.0 GB
- [x] G4: docs count 16 + persona.md + ADR 0003 — terpenuhi
- [x] G5: cross-refs valid (tersertifikasi saat rebrand)
- [x] G6 (symlinks): AGENTS/SOUL/TODO sebagai copy biasa (Windows symlink butuh privilege — keputusan sadar)
- [x] G7: cargo fmt --all --check PASS
- [x] G7.5: cargo clippy -p pitipiwpiw-app -D warnings PASS (dead_code di-allow di 3 modul skeleton; lepas saat E1 memakai fungsi)
- [ ] G8: cargo build --release + binary ≤ 10 MB — disk lega, siap jalan
- [ ] G1/G2/G8 --workspace penuh (runtime D5-D7) — menyusul setelah D5-D7

## Post-Gates
- [ ] Ganti app/assets/icon.png placeholder → icon real
- [ ] LICENSE (MIT OR Apache-2.0) — match upstream inti
- [ ] CI workflow (.github/workflows) G1-G8
- [ ] Update docs/todo.md + CHANGELOG saat tiap milestone

## Blocked / Menunggu
- (kosong — disk teratasi 8 GB; deps dioxus ter-cache; WU cache via task harian 09:00)
- Keputusan pending (owner): scrub `ZEROCLAW_PROVIDER_API_KEY` di runbooks/deploy-windows.md (satu-satunya nama eksternal di docs user-facing) — menunggu keputusan scrub.

## Infra lingkungan (di luar repo)
- [x] Task Scheduler "C-Drive-AutoClean" harian 09:00 → HermesWorkspace/tools/c_drive_clean_now.ps1 (self-elevating, log c_clean.log)
- [x] C: dibersihkan besar-besaran 2026-11-29: 3.6 → 8.0 GB (WSL Debian unregistered, MT5 histori demo, cache browser/npm/Claude)
- [x] WSL Debian bisa reinstall kapan pun: `wsl --install -d Debian`
- [x] Kredensial Desktop (composio/Tails/repo) tercatat — hanya masuk repo via secrets, tidak pernah literal
