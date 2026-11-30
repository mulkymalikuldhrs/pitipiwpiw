# PITIPIWPIW — GRAPH (Peta Struktur Proyek)

Peta supaya tidak tersesat di hutan crate sendiri.

Tanggal: 2026-11-28  
Versi: 1.1

---

## 1. File Tree Lengkap

```
C:\Users\Hi\Pitipiwpiw\
├── Cargo.toml                     # Workspace root — members=["app"], exclude=["runtime"]
├── rust-toolchain.toml            # Pin 1.96.0 + clippy + rustfmt
├── .gitignore                     # target/, dx-target/, .env, node_modules
├── .vscode\
│   └── settings.json              # rust-analyzer check command, format on save
│
├── app\                           # ← PITIPIWPIW (Dioxus 0.7.5 desktop, workspace member)
│   ├── Cargo.toml                 # dioxus desktop, reqwest, tokio, serde, tracing
│   ├── dioxus.toml                # Window 420×320, title PITIPIWPIW
│   ├── assets\
│   │   └── icon.png               # 1×1 placeholder (ganti sebelum release)
│   ├── src\
│   │   ├── main.rs                # Entry: wiring Gundukan (morph pill 320×48) + coroutine Cek Napas + (persiapan) polling Kandang
│   │   ├── gateway.rs             # GatewayClient (header aktor x-duct-actor) + KandangClient (Bearer, approvals, assert_loopback) + 3 test kontrak → specs.md §6.1
│   │   ├── overlay.rs             # Gundukan E1: morph jendela utama jadi pill, hit-test, heartbeat, fullscreen gate → specs.md §6.2
│   │   ├── theme.rs               # [D4] Design tokens → design.md §2
│   │   └── components\            # (kosong — Phase lanjut)
│   └── dx-target\                 # CARGO_TARGET_DIR (di-gitignore; auto-cleaner bisa hapus)
│
├── runtime\                       # ← Pipipiw Core v0.9.0 sparse (workspace sendiri, EXCLUDE dari root;
│   │                              #    checkout upstream — modul internal vendored, nama crate tidak disebut)
│   ├── Cargo.toml                 # 29 workspace members upstream
│   ├── crates\
│   │   ├── (modul API core)       # Trait memori (186-787), core types
│   │   ├── (modul memori)         # vector, rerank + [D5] self_rag.rs
│   │   ├── (modul providers)      # router, reliable + [D6] fusion.rs, routing_strategy.rs
│   │   ├── (modul Pintu Pipipiw)  # server REST :42617 + [D7] mcp_server.rs
│   │   ├── (modul runtime)        # service, agent loop
│   │   ├── (modul plugins)        # host plugin (343KB source)
│   │   ├── (modul SOP graph)      # nodes/edges + state
│   │   ├── (modul config)         # platform docker, native
│   │   └── ... (16 modul internal vendored lain: infra, log, tls, channels, tools, dst.)
│   ├── apps\
│   │   ├── (app referensi tray)   # tray/mod.rs setup_tray (referensi D3)
│   │   ├── (app CLI upstream)     # CLI app internal
│   │   └── (app relay upstream)   # relay internal — kaitan Pipa :3000
│   ├── tools\
│   │   └── fill-translations\     # upstream tool (wajib ada untuk workspace resolve)
│   └── xtask\                     # upstream build tasks (wajib ada)
│
├── docs\                          # ← 14 dokumen inti (Bahasa Indonesia)
│   ├── _index.md                  # B12 — indeks dokumen
│   ├── persona.md                 # Sumber kebenaran identitas & tabel pemetaan
│   ├── soul.md                    # B1 — identitas + konteks
│   ├── prd.md                     # B2 — kebutuhan produk
│   ├── architecture.md            # B3 — arsitektur + Dinding Identitas + modul map
│   ├── specs.md                   # B4 — API contract + symbol anchors
│   ├── design.md                  # B5 — antislop-ui tokens
│   ├── criteria.md                # B6 — G1-G8 gates
│   ├── agents.md                  # B7 — panduan coding agents
│   ├── blueprint.md               # B8 — copy blueprint plan
│   ├── graph.md                   # B9 — file ini
│   ├── structure.md               # B10 — struktur workspace detail
│   ├── adr\
│   │   └── 0001-zeroclaw-dioxus-split.md  # B11 — keputusan arsitektur (nama file historis upstream; isi ADR memakai kosakata PITIPIWPIW)
│   └── runbooks\
│       ├── deploy-windows.md      # B13 — SOP deploy (boleh nama internal vendored)
│       └── debug-memory.md        # B14 — SOP debug memory (boleh nama internal vendored)
│
├── scripts\                       # (kosong — helper scripts saat perlu)
└── .github\
    └── workflows\                 # (kosong — CI pipeline G1-G8 saat perlu)
```

**Dinding Identitas di file tree**: entri `runtime/` disebut per peran, bukan nama crate. Path crate spesifik hanya boleh muncul di runbook developer dengan catatan "nama internal vendored".

---

## 2. Dependensi Antar Dokumen

```mermaid
graph TD
    PSN[persona.md] -->|pemetaan & gaya| SOUL
    IDX[_index.md] --> PSN
    IDX --> SOUL[soul.md]
    IDX --> PRD[prd.md]
    IDX --> ARCH[architecture.md]
    IDX --> SPEC[specs.md]
    IDX --> DES[design.md]
    IDX --> CRIT[criteria.md]
    IDX --> AG[agents.md]
    IDX --> BP[blueprint.md]
    IDX --> GRAPH[graph.md]
    IDX --> STRUCT[structure.md]
    IDX --> ADR[adr/0001]
    IDX --> RB1[runbooks/deploy-windows.md]
    IDX --> RB2[runbooks/debug-memory.md]

    SOUL -->|preferensi| DES
    PRD -->|FR/NFR| CRIT
    ARCH -->|modul map + Dinding Identitas| SPEC
    SPEC -->|contracts| AG
    CRIT -->|gates| AG
    BP -->|source| ARCH
    BP -->|source| CRIT
    ADR -->|keputusan| ARCH
    STRUCT -->|detail| GRAPH
```

---

## 3. Peta Integrasi (App ↔ Pipipiw Core)

| App Module | Layanan/Modul internal (peran) | Endpoint/Mechanism | Phase |
|-----------|---------------|--------------------|----|
| `gateway.rs` | Pintu Pipipiw (:42617) + Kandang (:7420) | REST `/api/v1/*`; approvals `/api/status`, `/api/approvals/{id}/approve|deny` (Bearer) | D2 |
| `main.rs` **Cek Napas** | Pintu Pipipiw | GET `/health`, tiap 5 detik; wiring Gundukan; (persiapan) polling Kandang | A6 stub → D2 real |
| `overlay.rs` (Gundukan E1) | (app internal, Windows API) | morph pill 320×48, hit-test klik, heartbeat topmost, fullscreen gate; stub non-Windows | D3 → E1 |
| `theme.rs` | — | local tokens | D4 |
| MemoryTab (future) | modul memori | POST `/memory/search`, GET `/memory/stats` | FR-4 |
| ToolsTab (future) | modul plugins | GET `/tools`, POST `/tools/{n}/invoke` | FR-5 |
| SOPGraphTab (future) | modul SOP graph | GET `/sop/graph` | FR-6 |
| ConfigTab (future) | modul config | GET/PUT `/config` | FR-7 |
| `self_rag.rs` | modul memori | (library internal) | D5 |
| `fusion.rs`, `routing_strategy.rs` | modul providers | (library internal) | D6 |
| `mcp_server.rs` | Pintu Pipipiw | MCP protocol | D7 |
| Izin Dulu (Gundukan) | Kandang (:7420) | `GET /api/status` + `POST /api/approvals/{id}/approve|deny` (KandangClient Bearer); policy **Aturan Main**, **Buku Harian** | FR approval |

---

## 4. Aliran Build

```mermaid
graph LR
    T[rust-toolchain.toml<br/>pin 1.96.0] -->|rustup auto-install| MSVC[1.96.0-msvc]
    MSVC --> APP_CHECK[cargo check -p pitipiwpiw-app]
    MSVC --> RT_CHECK[cargo check modul internal vendored]
    APP_CHECK --> G1[Gate G1]
    RT_CHECK --> G1
    G1 --> G2[cargo test]
    G2 --> G8[cargo build --release<br/>strip + lto=thin]
    G8 --> BIN[dx-target/release/pitipiwpiw-app.exe<br/>≤ 10MB]
```

**Catatan kritis**:
- Modul internal vendored dicek lewat `runtime/` workspace sendiri (bukan root).
- `CARGO_TARGET_DIR` harus explicit Windows path — lihat `agents.md` §2.1.
- dx-target bisa dihapus auto-cleaner → rebuild selective, bukan error.

---

*Graph ini adalah peta navigasi. Update saat struktur berubah (ADR baru, file baru).*
