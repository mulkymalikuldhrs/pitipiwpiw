# TODO — PITIPIWPIW

Status board hidup. Sinkron dengan docs/criteria.md (gates) dan blueprint.md (fase). Nama mengikuti docs/persona.md.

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
- [ ] `PipaClient` set `x-duct-actor: human:owner` di semua request (kontrak ADR 0002 §3.1)
- [ ] `KandangClient` Bearer token (env `KANDANG_HUB_TOKEN`) untuk `/api` kecuali `/api/health`
- [ ] Semua server tolak origin non-loopback (test origin ditolak)
- [ ] Overlay jadi fitur **Izin Dulu** popup (tombol `Boleh` / `Jangan`) — lihat ADR 0002 §5

## Phase D — Code Skeletons
- [ ] D2 `app/src/gateway.rs` — typed REST client → Pintu Pipipiw :42617 (specs.md §6.1)
- [ ] D3 `app/src/overlay.rs` — Mode Tempel, jendela Izin Dulu → specs.md §6.2 + ADR 0002 §5
- [ ] D4 `app/src/theme.rs` — design tokens → design.md §2
- [ ] D5 `runtime/.../self_rag.rs` + unit test → specs.md §6.4 (internal vendored)
- [ ] D6 `runtime/.../{fusion,routing_strategy}.rs` → specs.md §6.5
- [ ] D7 `runtime/.../mcp_server.rs` — tetap sebagai endpoint internal Pintu Pipipiw, bukan produk user-facing (ADR 0002 §5) → specs.md §6.6

## Phase E — Antarmuka Proaktif & Personalisasi (ADR 0003)
- [ ] E1 Gundukan Mini: overlay refactor — topmost + skip_taskbar + no-activate (Win32 FFI `#[cfg(windows)]`) + posisi top-center; klik → restore jendela utama (ADR 0003 §2)
- [ ] E2 Izin Dulu popup di gundukan: tombol `Boleh` / `Jangan` langsung dari pill (ADR 0002 §5 + ADR 0003 §4)
- [ ] E3 Denyut v0: simpan sinyal klik/dismiss/stop-asking ke tabel preferensi lokal (on-device murni) (ADR 0003 §3)
- [ ] E4 Smart alarm 3 lapis: quiet hours user → pola statistik jam aktif → gating ringan; epsilon eksplorasi 5%; fullscreen detect `SHQueryUserNotificationState` (ADR 0003 §3.1)
- [ ] E5 Wawasan (/insight): render pola yang dipelajari + tombol edit/reset (legible & correctable) (ADR 0003 §3.2)
- [ ] FR-12 Status live di pill: "N agent jalan, M nunggu izin, K error" + sparkline Cek Napas (ADR 0003 §4)
- [x] Riset lapangan: 7 repo notch/island + 5 sumber personalisasi (Coco arXiv 2611.13457, Lehigh arXiv 2602.04000, Memo docs, Qualcomm, AppBar API MS Learn) → didokumentasikan di ADR 0003

## Gates G1-G8 (criteria.md)
- [ ] G3-pre: disk free ≥ 1.5 GB (jalankan dulu, wajib)
- [ ] G1: cargo check --workspace (root app + runtime crates)
- [ ] G2: cargo test --workspace — termasuk kasus kontrak aktor/token/origin (ADR 0002 §5)
- [ ] G3-post: disk ≥ 500 MB
- [ ] G4: docs count — terpenuhi (16, termasuk persona.md + ADR 0002) — verify count
- [ ] G5: cross-refs valid
- [ ] G6: cargo fmt --all --check
- [ ] G7: cargo clippy -D warnings (app)
- [ ] G8: cargo build --release + binary ≤ 10 MB

## Post-Gates
- [ ] Ganti app/assets/icon.png placeholder → icon real
- [ ] LICENSE (MIT OR Apache-2.0) — match upstream inti
- [ ] CI workflow (.github/workflows) G1-G8
- [ ] Update docs/todo.md + CHANGELOG saat tiap milestone

## Blocked / Menunggu
- Windows Update cache cleanup (butuh admin) — kandidat recover disk
- cargo check -p pitipiwpiw-app penuh (perlu unduh deps dioxus; disk budget)
