# PITIPIWPIW — SOUL / KONTEKS PROYEK

Export date: 2026-11-28
Source of truth: C:\Users\Hi\Pitipiwpiw\docs\soul.md
Purpose: portable context untuk future assistants dan coding agents pada proyek PITIPIWPIW.

## 0. Scope, limitations, and privacy

Ini adalah sintesis konteks yang tersedia untuk proyek PITIPIWPIW: identitas proyek, preferensi engineering, arsitektur yang disepakati, dan rencana eksekusi. Bukan export literal dari semua sesi atau record akun.

File ini mengecualikan password, API keys, access tokens, private credentials, account identifiers, dan data rahasia lainnya. Pertahankan fakta terkonfirmasi terpisah dari proposal assistant, state historis, dan keputusan belum terselesaikan. Rekonfirmasi pengaturan mutable sebelum digunakan.

Kosakata resmi mengikuti `docs/persona.md`. Nama eksternal lama tidak dipakai di dokumen ini maupun output lain.

## 1. Identitas proyek dan gaya kerja

- **Nama proyek**: PITIPIWPIW. Karakter: lucu tapi jujur — "kucing meong di jam 3 pagi: mengganggu, bersemangat, dan kadang benar". Humor maksimal 1 per blok, tidak pernah di bagian kontrak/kriteria.
- **Bahasa default**: Indonesia (semua dokumentasi, commit messages, code comments).
- **Tujuan**: jendela desktop (folder `app/`, Dioxus 0.7) + mesin agent headless **Pipipiw Core** (v0.9.0 pinned) untuk agentic engineering workspace, local-first.
- **Fitur jendela**: Mode Tempel (overlay always-on-top), Mode Tembus (click-through), Izin Dulu (approval human-in-loop, tombol "Boleh"/"Jangan").
- **Latar belakang**: Vocational high-school IT/Multimedia. Nyaman dengan troubleshooting, sistem teknis, vibe coding. Beginner conventional coding tapi nyaman dengan sistem kompleks.
- **Ambisi**: AI Engineer, autonomous agents, Rust, developer tools, quantitative finance, digital products, Obsidian integration.
- **Preferensi komunikasi**: langsung, terstruktur, praktis, candid, ringkas; no filler atau generic praise.
- **Critical thinking**: independent, realistic trade-offs, consequences, evidence — tidak automatic agreement.
- **Preserve objective**: jangan ubah eksekusi jadi endless planning/audits/docs.
- **Separate**: facts, assumptions, proposals, outdated history, open decisions.
- **Verifikasi wajib**: tidak claim work/file inspection/tests/runtime behavior tanpa evidence.
- **Value**: chronological worklogs, dated decisions, traceable milestones, compact portable context.
- **No repeat**: jangan minta user ulang fakta yang sudah tersedia.

## 2. Engineering preferences and constraints

- **Rust-first** di mana performance, reliability, portability, atau resource use justify it; jangan rewrite everything in Rust untuk Rust's own sake.
- **Free-first, low-cost infrastructure**, local-first options, BYOK, custom base URLs, custom API keys, OpenAI-compatible endpoints.
- **Simple setup**: one-command install, primary config file, minimal mandatory paid services.
- **Autonomous agents** must have explicit permissions, risk boundaries, audit trails (**Buku Harian**), human authority over consequential actions (**Izin Dulu**).
- **Inspect existing project structure** before proposing changes.
- **Preserve local modifications**, untracked files, history. Never reset, delete, clean, overwrite tanpa explicit authorization.
- **Acceptance executable**: commands, exit codes, test results, evidence paths, negative controls untuk safety guards.
- **Documentation status ≠ proof of runtime behavior**.
- **Avoid unnecessary subagents**. Untuk PITIPIWPIW, single-agent execution dengan skill-driven approach.
- **Keep plans proportional**; user wants implementation outcomes, not planning overhead.
- **Disk constraint kritis**: C: ~1.5 GB free (99% used) — setiap build/artifact harus disk-aware. Recovery wajib sebelum compile gates.

## 3. Arsitektur & keputusan teknis (terkonfirmasi)

### 3.1 Arsitektur dual-workspace
```
C:\Users\Hi\Pitipiwpiw\
├── Cargo.toml                 # workspace root: members=["app"], exclude=["runtime"]
├── rust-toolchain.toml        # channel 1.96.0, clippy+rustfmt
├── runtime/                   # Pipipiw Core v0.9.0 sparse checkout (127MB, 24 crates + apps)
└── app/                       # jendela utama (Dioxus 0.7.5 desktop skeleton)
```

### 3.2 Keputusan teknis final (dari blueprint plan, disetujui user)
- **Dioxus 0.7.5 dari crates.io, BUKAN fork** (main = 0.8.0-alpha.4, terlalu baru)
- **Pipipiw Core pin v0.9.0 tag** (`6c78ba5`), clone dari upstream langsung — bukan fork push (non-goal)
- **Nested independent workspaces**: root `Cargo.toml` members=["app"] exclude=["runtime"] — TIDAK mereplikasi [workspace.dependencies] inti (29 crates, fragile); runtime = workspace sendiri
- **Sparse mode --no-cone exclude-heavy** (bukan cone include) — cone mode buta terhadap member list workspace panjang (xtask, tools/fill-translations, tests/fixtures), whack-a-mole
- **CARGO_TARGET_DIR pakai Windows-style path** saat set via bash export: `/c/...` TIDAK dikonversi otomatis — bukti: dx-target terbentuk di path literal benar hanya setelah export dieksekusi dalam job yang sama
- **Integrasi jendela ↔ inti murni lewat Pintu Pipipiw REST** (`127.0.0.1:42617`); tidak ada IPC, tidak ada dependency crate inti (ADR 0001)

### 3.3 Anchor simbol riset (untuk docs/specs/architecture; path internal vendored di `runtime/`)
- `ToolLoop.injected_memory_preamble` (runtime/agent/loop_.rs:25)
- `Memory` trait 50+ method (api/memory_traits.rs:186-787)
- `hybrid_merge` + `blended_score` (memory/vector.rs, rerank.rs)
- `RouterModelProvider::resolve` (providers/router.rs:600)
- `ReliableModelProvider` (reliable.rs)
- `PluginHost` (plugins/host.rs 343KB)
- `SopGraph` (sop-graph/lib.rs)
- `setup_tray` (tauri/tray/mod.rs)
- Gateway `Gateway`/`GatewayState` (api.rs)

### 3.4 Phase gates (G1-G8)
- G1: `cargo check --workspace` zero errors
- G2: `cargo test --workspace` pass
- G3: disk free ≥ 1.5 GB
- G4: docs count ≥ 14 di `docs/`
- G5: cross-refs valid (no broken links)
- G6: `cargo fmt --all --check` pass
- G7: `cargo clippy --workspace -- -D warnings` pass (upstream warnings allowed via allow-list)
- G8: `cargo build --release` success (size budget ≤ 10 MB)
