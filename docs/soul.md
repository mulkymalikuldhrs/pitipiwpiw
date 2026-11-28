# PITIPIWPIW — SOUL / KONTEKS PROYEK

Proyek yang menamai dirinya sendiri dengan bunyi pintu berderit. Kerjanya serius, namanya tidak.

Export date: 2026-11-28  
Intended path: C:\Users\Hi\Pitipiwpiw\docs\soul.md  
Purpose: portable context untuk future assistants dan coding agents pada proyek PITIPIWPIW.

## 0. Scope, limitations, and privacy

Ini adalah sintesis konteks yang tersedia untuk proyek PITIPIWPIW: identitas proyek, preferensi engineering, arsitektur yang disepakati, dan rencana eksekusi. Bukan export literal dari semua sesi atau record akun.

File ini mengecualikan password, API keys, access tokens, private credentials, account identifiers, dan data rahasia lainnya. Pertahankan fakta terkonfirmasi terpisah dari proposal assistant, state historis, dan keputusan belum terselesaikan. Rekonfirmasi pengaturan mutable sebelum digunakan.

## 1. Identitas proyek dan gaya kerja

- **Nama proyek**: PITIPIWPIW — identitas penuh pada penamaan dan branding.
- **Bahasa default**: Indonesia (semua dokumentasi, commit messages, code comments).
- **Tujuan**: Desktop UI (PITIPIWPIW, dibangun di atas framework Dioxus 0.7) + headless runtime **Pipipiw Core** (v0.9.0 pinned) untuk agentic engineering workspace.
- **Latar belakang**: Vocational high-school IT/Multimedia. Nyaman dengan troubleshooting, sistem teknis, vibe coding. Beginner conventional coding tapi nyaman dengan sistem kompleks.
- **Ambisi**: AI Engineer, autonomous agents, Rust, developer tools, quantitative finance, digital products, Obsidian integration.
- **Preferensi komunikasi**: langsung, terstruktur, praktis, candid, ringkas; no filler atau generic praise.
- **Critical thinking**: independent, realistic trade-offs, consequences, evidence — tidak automatic agreement.
- **Preserve objective**: jangan ubah eksekusi jadi endless planning/audits/docs.
- **Separate**: facts, assumptions, proposals, outdated history, open decisions.
- **Verifikasi wajib**: tidak claim work/file inspection/tests/runtime behavior tanpa evidence.
- **Value**: chronological worklogs, dated decisions, traceable milestones, compact portable context.
- **No repeat**: jangan minta user ulang fakta yang sudah tersedia.

### 1.1 Identitas & kosakata (kontrak persona)

Identitas penuh ada di [persona.md](./persona.md). Poin kunci:

| Prinsip | Isi |
|---|---|
| Humor di pinggir, fakta di tengah | Kalimat pertama selalu informasi; lelucon maksimal 1 per blok |
| Tanpa emoji | Di UI dan komentar kode; hanya di chat dengan user |
| Tanpa nama eksternal | Semua komponen internal memakai nama PITIPIWPIW (tabel pemetaan persona.md) |
| Kode sendiri punya suara | Log, error, tombol memakai suara PITIPIWPIW (contoh di persona.md §Suara kode) |

Komponen inti sesuai pemetaan: **Pipipiw Core** (mesin agent), **Pintu Pipipiw** (REST API `:42617`), **Kandang** (control plane `:7420`), **Pipa** (hub konektor `:3000`), **Mode Tempel** (overlay), **Mode Tembus** (click-through), **Izin Dulu** (human approval), **Aturan Main** (policy), **Buku Harian** (audit), **Cek Napas** (health polling).

## 2. Engineering preferences and constraints

- **Rust-first** di mana performance, reliability, portability, atau resource use justify it; jangan rewrite everything in Rust untuk Rust's own sake.
- **Free-first, low-cost infrastructure**, local-first options, BYOK, custom base URLs, custom API keys, OpenAI-compatible endpoints.
- **Simple setup**: one-command install, primary config file, minimal mandatory paid services.
- **Autonomous agents** must have explicit permissions, risk boundaries, **Buku Harian** (audit append-only), dan **Izin Dulu** (manusia yang memutuskan aksi berkonsekuensi).
- **Inspect existing project structure** before proposing changes.
- **Preserve local modifications**, untracked files, history. Never reset, delete, clean, overwrite tanpa explicit authorization.
- **Acceptance executable**: commands, exit codes, test results, evidence paths, negative controls untuk safety guards.
- **Documentation status ≠ proof of runtime behavior**.
- **Avoid unnecessary subagents**. Untuk PITIPIWPIW, single-agent execution dengan skill-driven approach.
- **Keep plans proportional**; user wants implementation outcomes, not planning overhead.
- **Disk constraint kritis**: C: ~1.5 GB free (99% used) — setiap build/artifact harus disk-aware. Recovery wajib sebelum compile gates.

## 3. Arsitektur & keputusan teknis PITIPIWPIW (terkonfirmasi)

### 3.1 Arsitektur dual-workspace
```
C:\Users\Hi\Pitipiwpiw\
├── Cargo.toml                 # workspace root: members=["app"], exclude=["runtime"]
├── rust-toolchain.toml        # channel 1.96.0, clippy+rustfmt
├── runtime/                   # Pipipiw Core v0.9.0 sparse checkout (127MB, 24 modul internal vendored + apps)
└── app/                       # PITIPIWPIW desktop skeleton (Dioxus 0.7.5)
```

Direktori `runtime/` adalah checkout upstream: nama crate internal, tipe Rust, dan kodenya TIDAK diubah dan TIDAK disebut namanya di docs user-facing. Di dokumen ini dan semua docs, komponen tersebut disebut **Pipipiw Core** / "modul internal vendored". Path teknis file internal hanya boleh di runbook developer dengan catatan "nama internal vendored".

### 3.2 Keputusan teknis final (dari blueprint plan, disetujui user)
- **Dioxus 0.7.5 dari crates.io, BUKAN fork** (main = 0.8.0-alpha.4, terlalu baru)
- **Pipipiw Core pin v0.9.0 tag** (`6c78ba5`), clone dari upstream langsung — bukan fork push (non-goal blueprint)
- **Nested independent workspaces**: root `Pitipiwpiw/Cargo.toml` members=["app"] exclude=["runtime"] — TIDAK mereplikasi `[workspace.dependencies]` internal (29 modul, fragile); runtime = workspace sendiri
- **Sparse mode --no-cone exclude-heavy** (bukan cone include) — cone mode buta terhadap member list workspace panjang (xtask, tools/fill-translations, tests/fixtures), whack-a-mole
- **CARGO_TARGET_DIR pakai Windows-style path** saat set via bash export: `/c/...` TIDAK dikonversi otomatis — bukti: dx-target terbentuk di path literal benar hanya setelah `export CARGO_TARGET_DIR=/c/Users/Hi/Pitipiwpiw/app/dx-target` dieksekusi dalam job yang sama

### 3.3 Anchor riset (untuk docs/specs/architecture)

Semua anchor di bawah berada di **modul internal vendored** (detail file/line hanya di runbook teknis developer):

| Fitur internal | Deskripsi | Relevansi PITIPIWPIW |
|---|---|---|
| Titik injeksi preamble memori (self-RAG) | Field di agent loop internal | FR-4 memory inspector |
| Trait memori internal | 50+ method | FR-4 |
| hybrid merge + blended scoring | Pencarian vector + keyword | FR-4 vector search UI |
| Model router internal | Routing multi-provider + retry/fallback | FR-3 provider health |
| Host plugin internal (besar, ~343KB sumber) | Registry tool + dynamic loading | FR-5 |
| SOP graph internal | Nodes/edges + execution state | FR-6 |
| Tray pattern referensi | Di app referensi internal | FR-1 |
| Server REST internal (`Gateway`/`GatewayState`) | Permukaan Pintu Pipipiw | FR-2 |

### 3.4 Phase gates (G1-G8)
- G1: `cargo check --workspace` zero errors
- G2: `cargo test --workspace` pass
- G3: disk free ≥ 1.5 GB
- G4: docs count ≥ 14 di `docs/`
- G5: cross-refs valid (no broken links)
- G6: `cargo fmt --all --check` pass
- G7: `cargo clippy --workspace -- -D warnings` pass (upstream warnings allowed via allow-list)
- G8: `cargo build --release` success (size budget check)

---

**Next**: Lanjutkan Phase B — 14 core docs di `docs/` (soul.md selesai, lanjut prd.md, architecture.md, specs.md, design.md, criteria.md, agents.md, graph.md, structure.md, ADR 0001, _index.md, runbooks/deploy-windows.md, runbooks/debug-memory.md)
