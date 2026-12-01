# PITIPIWPIW

> A small cat that sticks to your screen. Wide awake at 3 a.m. Occasionally right.

**PITIPIWPIW** is a desktop window for a personal agent engine — built as a human-in-the-loop interface: an agent working in the background stays *reachable* through the "Gundukan" pill, and every risky action stops until a human presses a button.

**Status**: v0.1.5 — first Windows release: `dist/pitipiwpiw-0.1.5-win-x64.exe` (9.3 MB) + `.sha256`. Gundukan pill, studio, Izin Dulu, Attach mode, Click-through mode, Denyut v0, and configurable service addresses (CLI/UI/config) are done. See [docs/_index.md](docs/_index.md).

## Why It Exists

An agent engine working alone is scary: invisible, unstoppable, and quietly deciding. PITIPIWPIW inverts the contract:

1. **The agent stays reachable** — a 320×48 top-center pill (Gundukan) always lives; the full window is summoned only when needed.
2. **Risky actions need permission** — *Izin Dulu* approval flow: the agent pauses, the pill shows what it wants to do (target + action + hash), and the human decides `Boleh` / `Jangan`.
3. **Fail-closed** — the client refuses to send to any non-loopback origin before the server gets a chance to reject; tokens travel only through env, never in files.

## Architecture

```
┌─────────────────┐   REST :42617   ┌──────────────────┐
│  app/ (Rust,    │ ───────────────►│  Pintu Pipipiw    │
│  Dioxus+wry)    │                 │  (core gateway)   │
│  Gundukan pill  │                 └──────────────────┘
└───────┬─────────┘
        │ Bearer + x-duct-actor, REST :7420
        ▼
┌─────────────────────────────┐
│  Kandang (control plane)    │  approval queue, Rules,
│  /api/approvals + /api/status│  schedules, Daily Book
└─────────────────────────────┘
```

| Component | Role |
|-----------|------|
| **Pipipiw Core** ("the core") | Agent engine: memory, SOP graph, tool loop, providers |
| **Pintu Pipipiw** | REST gateway `127.0.0.1:42617` — the only door to the core |
| **Kandang** | Control plane `127.0.0.1:7420` — approvals, policy, schedules |
| **Pipa** | A2A/MCP connector hub (:3000) — relay, not an approval path |
| **app/** | Windows desktop app (WebView2 via wry) — Gundukan, dashboard, Izin Dulu |

Integration is strictly local REST + fail-closed loopback. Architecture decisions: [docs/adr/0002](docs/adr/0002-pitipiwpiw-identity-integration.md).

## Features

| Feature | Status | Meaning |
|---------|--------|---------|
| **Gundukan** | ✅ E1+E-vis | 320×48 top-center pill, always alive; `Buka Studio` unclips to the 480×640 dashboard; `Kembali ke Gundukan` clips it back; peeks 6 px while hidden; stays quiet in fullscreen; optional "hide until hover" (local persistence) |
| **Izin Dulu** | ✅ E2 | Approval popup in the pill: `Boleh` / `Jangan` → Kandang; 409 handled gracefully |
| **Denyut** | ✅ E3 | On-device preference signals (click/dismiss/stop-asking) → `%APPDATA%\Pitipiwpiw\denyut.jsonl` |
| **Smart alarm** | 📋 E4 | Personalization with eval/self-learning |
| **Insight** | 📋 E5 | Daily agent digest |
| **Attach mode** | ✅ | Always-on-top pill toggle (`Lepas Tempel` / `Mode Tempel`); window state follows |
| **Click-through mode** | ✅ | Clicks pass to the window below; active for 10 seconds, then reverts automatically |
| **Service addresses** | ✅ | Pintu Pipipiw & Kandang, loopback-only, via `--pintu-url`/`--kandang-url`, the UI panel, or `gundukan.json` |

## Quick Start

Release prerequisites: Windows 10 1809+ with WebView2. Building from source: Rust 1.96.0 (pinned by `rust-toolchain.toml`) and at least 500 MB of free disk.

```powershell
git clone https://codeberg.org/mulkymalikuldhr/pitipiwpiw.git  # primary source
# mirror: https://gitlab.com/mulkymalikuldhr/pitipiwpiw
cd pitipiwpiw\app

# Cargo needs a separate target dir (the repo hosts runtime/ as another workspace)
$env:CARGO_TARGET_DIR = "$PWD\dx-target"
cargo run -p pitipiwpiw-app
```

The app runs without the core: Cek Napas shows "pintu tak terjangkau" — that is normal; Gundukan stays alive.

### Environment variables

| Variable | Purpose |
|----------|---------|
| `KANDANG_HUB_TOKEN` | Kandang bearer token (approvals, E2+) |
| Provider API key | env only — see the [deploy runbook](docs/runbooks/deploy-windows.md) |

Tokens never enter files and are never committed.

## Layout

```
pitipiwpiw/
├── app/        # desktop window (workspace member): main.rs, overlay.rs, gateway.rs
├── runtime/    # upstream Pipipiw Core checkout (separate workspace, gitignored)
└── docs/       # 21 Indonesian documents — source of truth
```

## Documentation

Full index: [docs/_index.md](docs/_index.md)

| Topic | Document |
|-------|----------|
| Product & PRD | [docs/prd.md](docs/prd.md) |
| Architecture | [docs/architecture.md](docs/architecture.md) |
| API contract (Pintu + Kandang) | [docs/specs.md](docs/specs.md) |
| ADRs (decisions) | [docs/adr/](docs/adr/) — 0001..0006 |
| Design system | [docs/design.md](docs/design.md) |
| Quality gates G1-G8 | [docs/criteria.md](docs/criteria.md) |
| Identity & vocabulary | [docs/persona.md](docs/persona.md) |
| Work plan | [docs/todo.md](docs/todo.md) |

## Development

```powershell
# Gates (from app/)
cargo check -p pitipiwpiw-app
cargo clippy -p pitipiwpiw-app -- -D warnings
cargo fmt --all --check
cargo test -p pitipiwpiw-app   # 39 tests: gateway 14, alamat 6, prefs 6, denyut 4, overlay 2, katalog 3, mcp 3, bahasa 1
```

Conventions: Indonesian documentation, persona vocabulary in [docs/persona.md](docs/persona.md), quality gates G1-G8 are a contract that must not be silently lowered. Upstream code in `runtime/` is never modified.

## License

MIT — [LICENSE](LICENSE). Upstream code in `runtime/` follows its own license.
