# TODO — PITIPIWPIW

Status board hidup. Sinkron dengan docs/criteria.md (gates G1-G8) dan blueprint.md (fase).

## Phase C — Root Manifests
- [x] README.md
- [x] AGENTS.md (copy docs/agents.md)
- [x] CLAUDE.md
- [x] SOUL.md (copy docs/soul.md)
- [x] CHANGELOG.md
- [x] TODO.md (file ini)
- [x] Rebrand penuh ke identitas PITIPIWPIW (2026-11-28)

## Phase D — Code Skeletons
- [ ] D2 `app/src/gateway.rs` — typed REST client ke Pintu Pipipiw → specs.md §6.1
- [ ] D3 `app/src/overlay.rs` — Mode Tempel (transparent, always-on-top) → specs.md §6.2
- [ ] D4 `app/src/theme.rs` — design tokens → design.md §2
- [ ] D5 `runtime/crates/zeroclaw-memory/src/self_rag.rs` (vendored) + unit test → specs.md §6.4
- [ ] D6 `runtime/crates/zeroclaw-providers/src/{fusion,routing_strategy}.rs` (vendored) → specs.md §6.5
- [ ] D7 `runtime/crates/zeroclaw-gateway/src/mcp_server.rs` (vendored) → specs.md §6.6

## Gates G1-G8 (docs/criteria.md §2 — kontrak, jangan diturunkan)
- [ ] G3-pre: disk free ≥ 1.5 GB (jalankan dulu, wajib)
- [ ] G1: `cargo check --workspace` exit 0 (root app + crate inti)
- [ ] G2: `cargo test --workspace` exit 0, 0 failed
- [ ] G3-post: disk ≥ 500 MB
- [ ] G4: docs ≥ 14 di `docs/` + ADR ≥ 1 + runbooks ≥ 2 — verify count
- [ ] G5: cross-refs valid, 0 broken links
- [ ] G6: `cargo fmt --all --check` exit 0
- [ ] G7: `cargo clippy --workspace -- -D warnings` exit 0 (app workspace)
- [ ] G8: `cargo build --release` + binary ≤ 10 MB + launch OK

## Post-Gates
- [ ] Ganti app/assets/icon.png placeholder → icon real
- [ ] LICENSE (MIT OR Apache-2.0) — match upstream
- [ ] CI workflow (.github/workflows) G1-G8
- [ ] Update docs/todo.md + CHANGELOG saat tiap milestone

## Blocked / Menunggu
- Windows Update cache cleanup (butuh admin) — kandidat recover disk
- cargo check -p pitipiwpiw-app penuh (perlu unduh deps dioxus; disk budget)
