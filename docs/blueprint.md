# Blueprint Plan: PITIPIWPIW — Inti Vendored + Jendela UI (Full Documentation Suite)

**Slug:** `pitipiwpiw-blueprint`
**Target root:** `C:\Users\Hi\Pitipiwpiw\` (clean, dedicated folder)
**Source of truth for all docs:** this blueprint + `agents.md` (points to `docs/` index)
**Mode:** plan-mode → approval → execute docs generation in-place.

> CATATAN: Rencana asli (disetujui user). Beberapa keputusan dieksekusi berbeda dari draft awal dan didokumentasikan di [ADR 0001](./adr/0001-pemisahan-jendela-inti.md), [ADR 0002](./adr/0002-pitipiwpiw-identity-integration.md) + structure.md — antara lain: folder runtime di `runtime/` (bukan `crates/`), sparse mode `--no-cone` exclude-heavy, root workspace exclude runtime, identitas penuh PITIPIWPIW. Draft di bawah dipertahankan apa adanya sebagai arsip keputusan awal; nama eksternal sudah diplesetkan per [persona.md](./persona.md).

---

## 1. Context & Core Decision (Non-Negotiable)

| Layer | Choice | Version Pin | Source |
|---|---|---|---|
| **Inti (Pipipiw Core)** | runtime vendored (modul upstream, pin v0.9.0 tag `6c78ba5`) | rust 1.96.0 | checkout upstream read-only |
| **Jendela (Body)** | Dioxus (crates.io, **not forked**) | **0.7.5 stable** | crates.io |
| **Project Name** | **PITIPIWPIW** (satu-satunya nama di UI/docs; inti = "modul vendored" tanpa nama) | — | persona.md |

**Architectural Contract**:
- Inti = agent headless (loop, memori, providers, plugins, MCP server internal).
- Jendela = desktop app (Windows via WebView2/wry, tray, Mode Tempel, theming).
- **Communication**: Pintu Pipipiw REST API (localhost:42617) ↔ HTTP client UI. No IPC, no shared memory.
- **Hot-reload**: WASM skills inti + hot-reload Dioxus (dev) independent; production = static binaries.

---

## 2. Folder Structure (Self-Maintaining Agent-Friendly)

```
C:\Users\Hi\Pitipiwpiw\
├── .github/workflows/          # CI: check, test, clippy, fmt
├── .vscode/settings.json       # rust-analyzer, format on save
├── docs/                       # SOURCE OF TRUTH — all markdown
│   ├── _index.md, prd.md, specs.md, architecture.md, design.md
│   ├── soul.md, persona.md, criteria.md, agents.md, blueprint.md
│   ├── graph.md, structure.md, changelog.md, todo.md
│   ├── adr/0001-pemisahan-jendela-inti.md (pemisahan jendela dan inti)
│   ├── adr/0002-pitipiwpiw-identity-integration.md
│   └── runbooks/{deploy-windows.md, debug-memory.md}
├── runtime/                    # checkout inti v0.9.0 sparse — RUNTIME (workspace sendiri)
├── app/                        # PITIPIWPIW desktop app — Jendela utama
│   ├── Cargo.toml, dioxus.toml
│   ├── src/{main.rs, gateway.rs, overlay.rs, theme.rs, components/}
│   └── assets/{icon.ico, icon.png}
├── scripts/                    # Build / dev / maintenance
├── Cargo.toml                  # Workspace root (members = ["app"], exclude runtime)
├── rust-toolchain.toml         # channel = "1.96.0"
├── .gitignore, README.md, AGENTS.md, CLAUDE.md, SOUL.md, LICENSE
```

**Constraints baked in**:
- `C:\` space kritis → sparse checkout + `CARGO_TARGET_DIR=app\dx-target` + disk guard pre-build.
- `D:\` unmounted → no external target dir.
- Windows MSVC toolchain confirmed.
- Dioxus 0.7.5 (crates.io) — **no fork, no git submodule**, version locked.
- Sparse checkout: `--filter=blob:none --sparse`, exclude-heavy `--no-cone`.

---

## 3. Document Manifest

| File | Purpose | Cross-refs |
|---|---|---|
| `docs/prd.md` | Product Requirements | specs, architecture, criteria |
| `docs/specs.md` | Technical Specs (contracts, schemas) | architecture, blueprint |
| `docs/architecture.md` | System Architecture | graph, specs |
| `docs/design.md` | Design System (antislop-ui) | components, architecture |
| `docs/soul.md` | Project Identity | prd, criteria, agents |
| `docs/persona.md` | Aturan nama, kosakata, humor | semua docs |
| `docs/criteria.md` | Definition of Done — gates | prd, todo |
| `docs/agents.md` | Agent Orchestration | _index, structure |
| `docs/blueprint.md` | THIS FILE | all |
| `docs/graph.md` | Dependency Graph (Mermaid) | architecture |
| `docs/structure.md` | Code Conventions | specs, agents |
| `docs/adr/0001-...md` | Pemisahan jendela dan inti | architecture |
| `docs/adr/0002-...md` | Identitas penuh + integrasi tiga lapis | architecture, specs |
| `docs/runbooks/*` | Operations | architecture |

**All docs**: Indonesian; linked from `docs/_index.md`.

---

## 4. Execution Phases

### Phase A — Foundation
| Step | Action | Verification | Status |
|---|---|---|---|
| A1 | Create folder tree | tree matches | DONE |
| A2 | Write `Cargo.toml` workspace | manifest parse | DONE |
| A3 | `rust-toolchain.toml` (1.96.0) + `.gitignore` | rustup | DONE |
| A4 | Sparse checkout inti → `runtime/` | ls crates = 24 | DONE |
| A5 | `cargo check` core crates | Exit 0 | DONE (10m54s, 0 error) |
| A6 | App skeleton `app/` | skeleton written | DONE (check G1 pending) |

### Phase B — Core Docs
B1 soul.md → B2 prd.md → B3 architecture.md → B4 specs.md → B5 design.md → B6 criteria.md → B7 agents.md → B8 blueprint.md (this) → B9 graph.md → B10 structure.md → B11 ADR 0001 → B12 _index.md → B13-B14 runbooks. **DONE 14/14** (+ persona.md, ADR 0002 → 16).

### Phase C — Root Manifests
README.md, AGENTS.md (copy), CLAUDE.md, SOUL.md (copy), CHANGELOG.md, TODO.md. (Copy, bukan symlink — Windows symlink butuh admin.)

### Phase D — Code Skeletons
| Step | Target | Acceptance |
|---|---|---|
| D2 | `app/src/gateway.rs` — typed REST client → Pintu Pipipiw | cargo check -p pitipiwpiw-app |
| D3 | `app/src/overlay.rs` — Mode Tempel, jendela Izin Dulu | cargo check |
| D4 | `app/src/theme.rs` — token theming | cargo check |
| D5 | `runtime/.../self_rag.rs` + unit test (internal) | cargo test |
| D6 | `fusion.rs` + `routing_strategy.rs` (internal) | cargo test |
| D7 | `mcp_server.rs` — endpoint internal Pintu Pipipiw (ADR 0002 §5) | cargo check |

---

## 5. Skills Loaded for Agents

ponytail*, caveman, antislop*, headroom, rtk-tdd, spec-driven-development, constraint-driven-development, continuous-learning-v2.

---

## 6. Verification Gates

| Gate | Command | Threshold |
|---|---|---|
| G1 | `cargo check --workspace` | Exit 0 |
| G2 | `cargo test --workspace` | All pass (termasuk kontrak aktor/token/origin, ADR 0002 §5) |
| G3 | Disk free | ≥ 1.5 GB |
| G4 | Docs count | ≥ 14 |
| G5 | Cross-refs | No broken |
| G6 | `cargo fmt --check` | Clean |
| G7 | `cargo clippy -D warnings` | Clean (app) |
| G8 | `cargo build --release` + size | ≤ 10 MB |

---

## 7. Assumptions & Contingencies (Pre-Decided)

| Assumption | If False → Fallback |
|---|---|
| Runtime v0.9.0 compiles on 1.96.0 | Pin commit `6c78ba5`; patch versi crate bila perlu |
| Dioxus 0.7.5 WebView2 works OOTB | webview2 feature + loader dll |
| C: ≥ 1.5 GB after cleanup | clean-targets; bila < 1 GB → pause & report |
| Fork push credential | Clone upstream read-only (plan ini: non-goal push) |
| Bahasa Indonesia semua docs | front-matter `lang: en` bila perlu |
| No live trading | QNA = proyek terpisah, ADR baru |

## 8. Non-Goals (Explicit Out of Scope)

- No fork push / PR (read-only sparse checkout).
- No Dioxus fork (crates.io only).
- No custom renderer (Dioxus default).
- No QNA / trading logic integration.
- No iOS / Android / Web targets.
- No benchmark / load testing (Phase 2+).

## 9. Deliverable

Approval → execute Phase B+C docs → Phase D skeletons → Gates G1–G8. Output: `C:\Users\Hi\Pitipiwpiw\` siap Fase 1 (Self-RAG, Fusion, MCP server internal, Izin Dulu UX).

**Plan file:** `local://pitipiwpiw-blueprint-plan.md` → copied to `docs/blueprint.md` (this file).
