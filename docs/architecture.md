# PITIPIWPIW — ARSITEKTUR TEKNIS

Tiga pintu, satu kandang, dan pipa yang janji tidak bocor. Ini peta salurannya.

Tanggal: 2026-11-28  
Versi: 1.1  
Status: Final (dari blueprint plan)

---

## 0. Dinding Identitas

Aturan pemisahan nama antara dunia luar (UI, docs user-facing) dan dunia dalam (modul internal vendored):

| Aturan | Isi |
|---|---|
| UI tidak pernah menyebut nama internal | Tidak ada nama crate/modul vendored, nama upstream, nama brand fork di UI string, label, tooltip, log user-facing |
| UI hanya tahu istilah PITIPIWPIW | Pipipiw Core, Pintu Pipipiw, Kandang, Pipa, Mode Tempel, Mode Tembus, Izin Dulu, Aturan Main, Buku Harian, Cek Napas (tabel pemetaan di persona.md) |
| Path teknis internal hanya di runbook developer | `docs/runbooks/*.md` boleh menyebut path file internal dengan catatan "nama internal vendored" |
| Kode internal vendored tidak diubah | Direktori `runtime/` adalah checkout upstream — nama crate, tipe Rust, dan kodenya tetap apa adanya |
| Referensi arsitektur pakai nama layanan | Diagram dan kontrak menyebut layanan (Pintu Pipipiw `:42617`), bukan nama crate |

Pelanggaran Dinding Identitas = bug produk, bukan typo.

---

## 1. Overview Arsitektur

Topologi lengkap dengan pemetaan persona (detail kontrak REST di [specs.md](./specs.md)):

```mermaid
graph TB
    subgraph "User Space"
        U[User] -->|Keyboard/Mouse| APP[PITIPIWPIW<br/>Dioxus 0.7 Desktop]
    end

    subgraph "PITIPIWPIW App Process"
        APP -->|dioxus::launch| UI[UI Layer<br/>Components + State]
        UI -->|typed REST<br/>Cek Napas tiap 5 detik| GW_CLIENT[Client Pintu Pipipiw<br/>gateway.rs]
        UI -->|local| THEME[Theme Engine<br/>theme.rs]
        UI -->|local| OVERLAY[Gundukan pill<br/>overlay.rs]
        UI -->|Izin Dulu| APPROVAL[Approval Popup Gundukan<br/>tombol Boleh / Jangan]
    end

    subgraph "Pipipiw Core Process (si inti, separate)"
        GW_CLIENT -.->|HTTP/REST| GATEWAY[Pintu Pipipiw :42617<br/>REST API internal]
        GATEWAY --> RT[Pipipiw Core<br/>mesin agent: memori, SOP, tool loop]
        RT --> MEM[Memori<br/>vector + hybrid merge + self-RAG]
        RT --> PROV[Providers<br/>router + fusion + retry]
        RT --> PLUG[Plugins<br/>host plugin + tool registry]
        RT --> SOP[SOP Graph<br/>nodes/edges + state]
        RT --> SPAWN[Spawn/Commands<br/>lifecycle service]
    end

    subgraph "Layanan Sekitar"
        KANDANG[Kandang :7420<br/>control plane: misi, jadwal, policy, audit]
        PIPA[Pipa :3000<br/>hub konektor: relay A2A/MCP]
    end

    APP -->|Izin Dulu: pending via GET /api/status<br/>keputusan POST /api/approvals/{id}/approve|deny<br/>(KandangClient, Bearer)| KANDANG
    KANDANG -->|Aturan Main: policy first-match-wins| GATEWAY
    RT -->|Buku Harian: append-only 0600| KANDANG

    subgraph "Infrastructure (modul internal vendored)"
        CONFIG[Config]
        LOG[Logging]
        TLS[TLS]
        INFRA[Infra]
    end

    GATEWAY --> CONFIG
    RT --> CONFIG
    MEM --> CONFIG
    PROV --> CONFIG
    PLUG --> CONFIG
```

Keterangan pemetaan (tabel lengkap di [persona.md](./persona.md)):

| Diagram node | Nama PITIPIWPIW | Port | Peran |
|---|---|---|---|
| PITIPIWPIW App | PITIPIWPIW itu sendiri | — | Jendela utama |
| REST API internal | Pintu Pipipiw | 42617 | API REST untuk UI |
| Control plane | Kandang | 7420 | Misi, jadwal, policy, audit |
| Hub konektor | Pipa | 3000 | Relay A2A/MCP + antrian **Izin Dulu** |
| Runtime mesin agent | Pipipiw Core ("si inti") | — | Memori, SOP, tool loop |

---

## 2. Workspace Structure (Dual Workspace)

```mermaid
graph LR
    ROOT[PITIPIWPIW Root Workspace<br/>Cargo.toml<br/>members=["app"]<br/>exclude=["runtime"]]

    ROOT --> APP[app/<br/>PITIPIWPIW Dioxus App<br/>Independent workspace]
    ROOT -.->|exclude| RUNTIME[runtime/<br/>Pipipiw Core v0.9.0<br/>Own workspace]

    APP --> APP_CARGO[app/Cargo.toml<br/>dioxus 0.7.5 desktop]
    APP --> APP_SRC[app/src/<br/>main.rs, gateway.rs<br/>theme.rs, overlay.rs]
    APP --> APP_ASSETS[app/assets/<br/>icon.png]
    APP --> DIOXUS_TOML[app/dioxus.toml]

    RUNTIME --> ZC_CARGO[runtime/Cargo.toml<br/>29 modul workspace]
    RUNTIME --> ZC_CRATES[modul internal vendored<br/>24 library crates]
    RUNTIME --> ZC_APPS[apps/<br/>app CLI, app relay, app referensi tray]
    RUNTIME --> ZC_TOOLS[tools/xtask, fill-translations]
```

**Key principle**: Root workspace HANYA manage `app`. `runtime` adalah workspace terpisah penuh (Cargo.toml sendiri, 29 modul). TIDAK ada `[workspace.dependencies]` shared — ini deliberate untuk avoid fragility. Nama crate di `runtime/` tidak disebut di docs user-facing (Dinding Identitas); di sini cukup "modul internal vendored".

---

## 3. Modul Map — Pipipiw Core v0.9.0 (Runtime)

Semua modul berikut adalah modul internal vendored; namanya di docs diganti sesuai fungsi:

```mermaid
graph TD
    subgraph "Core Infrastructure"
        INFRA[Infra]
        CONFIG[Config]
        LOG[Logging]
        TLS[TLS]
        BUILDINFO[Buildinfo]
        MACROS[Macros]
        DIST[Dist]
    end

    subgraph "API & Proto"
        API[API core types]
        RPC_PROTO[RPC Proto]
        RPC_CLIENT[RPC Client]
        RELAY_PROTO[Relay Proto]
    end

    subgraph "Runtime Services"
        RUNTIME[Runtime Service]
        SPAWN[Spawn]
        COMMANDS[Commands]
        GATEWAY[Pintu Pipipiw :42617]
        HARDWARE[Hardware]
    end

    subgraph "Memory & Intelligence"
        MEMORY[Memori]
        PROVIDERS[Providers]
        EVAL[Eval]
    end

    subgraph "Extensibility"
        PLUGINS[Plugins]
        TOOL_PARSER[Tool Call Parser]
        TOOLS[Tools]
        SOP_GRAPH[SOP Graph]
        CHANNELS[Channels]
    end

    INFRA --> CONFIG
    CONFIG --> LOG
    LOG --> TLS
    API --> RPC_PROTO
    RPC_PROTO --> RPC_CLIENT
    RELAY_PROTO --> PIPA_RELAY[Relay App / Pipa :3000]

    RUNTIME --> SPAWN
    RUNTIME --> COMMANDS
    RUNTIME --> GATEWAY
    RUNTIME --> MEMORY
    RUNTIME --> PROVIDERS
    RUNTIME --> PLUGINS
    RUNTIME --> SOP_GRAPH
    RUNTIME --> HARDWARE

    MEMORY --> CHANNELS
    MEMORY --> TOOL_PARSER
    PROVIDERS --> API
    PLUGINS --> TOOLS
    PLUGINS --> CHANNELS

    GATEWAY --> RUNTIME
```

### 3.1 Modul Descriptions (Key Ones for PITIPIWPIW App)

| Modul internal vendored (peran) | Purpose | PITIPIWPIW App Relevance |
|-------|---------|-------------------|
| Modul Pintu Pipipiw (REST server) | REST API server, server instance + shared state | Primary integration point — FR-2 gateway client talks to this |
| Modul memori | Trait memori (50+ methods), vector storage, hybrid_merge, self-RAG | FR-4 memory inspector, self_rag.rs (Phase D5) |
| Modul providers | Model router resolve, ReliableProvider wrapper, fusion, routing strategy | FR-3 provider health, D6 fusion/routing_strategy |
| Modul runtime | Service management, spawn, lifecycle | FR-3 health, FR-7 config hot-reload |
| Modul plugins | Host plugin (343KB source), tool registry, dynamic loading | FR-5 tool invocation UI |
| Modul SOP graph | Nodes/edges, execution state | FR-6 SOP visualizer |
| Modul config | Config schema, DockerRuntime, NativeRuntime | FR-7 config management |
| Modul API core | Core types, traits, error types | Shared types for gateway client |

---

## 4. App Crate Structure (PITIPIWPIW)

```mermaid
graph TD
    APP[app crate<br/>pitipiwpiw-app]

    APP --> MAIN[main.rs<br/>Entry + App component]
    APP --> GATEWAY_RS[gateway.rs<br/>Typed REST client ke Pintu Pipipiw]
    APP --> THEME_RS[theme.rs<br/>Design tokens + CSS-in-Rust]
    APP --> OVERLAY_RS[overlay.rs<br/>Mode Tempel + Mode Tembus]
    APP --> COMPONENTS[components/<br/>HealthCard, AgentList<br/>MemoryInspector, ToolPanel<br/>SOPGraph, ConfigEditor]
    APP --> ASSETS[assets/<br/>icon.png]
    APP --> DIOXUS_TOML[dioxus.toml<br/>Window config]
```

### 4.1 Component Hierarchy (Planned)

```
App (root)
├── Header (title + Cek Napas indicator)
├── MainArea (tabs)
│   ├── DashboardTab
│   │   ├── HealthCard (Pintu Pipipiw + si inti)
│   │   ├── AgentList
│   │   └── QuickStats (memori, tools, SOP)
│   ├── MemoryTab
│   │   ├── MemoryInspector (search, vector query)
│   │   └── SelfRAGTrace (Phase D5+)
│   ├── ToolsTab
│   │   ├── ToolRegistry (list dari host plugin)
│   │   └── ToolInvoker (JSON params + result)
│   ├── SOPGraphTab
│   │   └── SOPVisualizer (mermaid/svg)
│   └── ConfigTab
│       └── ConfigEditor (TOML + validation)
├── OverlayToggle (Mode Tempel / Mode Tembus)
└── ThemeProvider (dark/warm mono)
```

Semua label komponen memakai kosakata PITIPIWPIW — Dinding Identitas berlaku di setiap string UI.

---

## 5. Data Flow — Key Sequences

### 5.1 App Startup → Cek Napas Pintu Pipipiw

```mermaid
sequenceDiagram
    participant User
    participant App as PITIPIWPIW
    participant GW as Client Pintu Pipipiw
    participant Gateway as Pintu Pipipiw :42617
    participant RT as Pipipiw Core

    User->>App: Launch
    App->>App: dioxus::launch(App)
    App->>GW: Spawn health check coroutine
    GW->>Gateway: GET /health (timeout 2s)
    Gateway->>RT: Check service status
    RT-->>Gateway: Health status
    Gateway-->>GW: JSON {status, version, uptime}
    GW-->>App: Update health signal
    App->>User: "napas normal (healthy)" / indikator hijau-kuning-merah
```

### 5.2 Tool Invocation Flow

```mermaid
sequenceDiagram
    participant User
    participant App as PITIPIWPIW
    participant GW as Client Pintu Pipipiw
    participant Gateway as Pintu Pipipiw :42617
    participant Plugins as Host Plugin
    participant Tool as Tool Implementation

    User->>App: Select tool + JSON params
    App->>GW: POST /tools/{name}/invoke
    GW->>Gateway: Forward request
    Gateway->>Plugins: Lookup tool + validate schema
    Plugins->>Tool: Execute with params
    Tool-->>Plugins: Result / Error
    Plugins-->>Gateway: Response
    Gateway-->>GW: JSON result
    GW-->>App: Update invocation history
    App->>User: Show result in panel
```

### 5.3 Memory Vector Search

```mermaid
sequenceDiagram
    participant User
    participant App as PITIPIWPIW
    participant GW as Client Pintu Pipipiw
    participant Gateway as Pintu Pipipiw :42617
    participant Mem as Memori (si inti)

    User->>App: Enter query + params (top_k, blend)
    App->>GW: POST /memory/search
    GW->>Gateway: Forward
    Gateway->>Mem: hybrid_merge(query, top_k, blend)
    Mem->>Mem: vector blended_score
    Mem->>Mem: rerank final scoring
    Mem-->>Gateway: Vec<ScoredEntry>
    Gateway-->>GW: JSON results
    GW-->>App: Update memory inspector
    App->>User: Render ranked results
```

### 5.4 Izin Dulu (Approval via Kandang)

```mermaid
sequenceDiagram
    participant App as PITIPIWPIW (Gundukan)
    participant KCLIENT as KandangClient (Bearer)
    participant KANDANG as Kandang :7420
    participant User as Manusia

    App->>KCLIENT: Cek Napas / polling pending (GET /api/status, tiap 5 detik)
    KCLIENT->>KANDANG: GET /api/status (Bearer)
    KANDANG-->>App: status + pending_approvals
    App-->>User: Approval Popup Gundukan (tombol Boleh / Jangan)
    User->>App: Keputusan
    App->>KCLIENT: POST /api/approvals/{id}/approve | deny (Bearer)
    KCLIENT->>KANDANG: Kirim keputusan
    KANDANG-->>KCLIENT: 200 (atau 409: sudah diputuskan / tempo habis)
    KANDANG->>KANDANG: Buku Harian append (audit, 0600)
```

Catatan: Pipa :3000 hanya relay A2A/MCP — bukan sumber approval UI.

Tanpa aturan yang cocok di **Aturan Main** (policy first-match-wins), aksi ditolak default.

---

## 6. Symbol Anchors (Riset References)

Semua anchor berada di **modul internal vendored**. Path file hanya di runbook developer ("nama internal vendored"); di sini cukup peran:

| Fitur internal | Peran | Purpose |
|--------|------|---------|
| Titik injeksi preamble memori (agent loop) | `ToolLoop.injected_memory_preamble` semantik | Memory injection point untuk self-RAG |
| Trait memori (50+ method) | `Memory` semantik | 50+ method surface — FR-4 inspector |
| hybrid merge | `hybrid_merge` semantik | Vector + keyword blend |
| blended score | `blended_score` semantik | Final relevance scoring |
| Model router | `RouterModelProvider::resolve` semantik | Model routing logic |
| Reliable wrapper | `ReliableModelProvider` semantik | Retry/fallback wrapper |
| Host plugin | `PluginHost` semantik (343KB source) | Tool registry, dynamic loading |
| SOP graph | `SopGraph` semantik | Graph execution state |
| Tray referensi | `setup_tray` semantik | System tray pattern (reference) |
| REST server | `Gateway`/`GatewayState` semantik | Permukaan Pintu Pipipiw |

---

## 7. Build & Deployment Architecture

```mermaid
graph LR
    subgraph "Development"
        DEV[Developer] -->|git clone| REPO
        REPO -->|rustup| TOOLCHAIN[1.96.0 MSVC]
        TOOLCHAIN -->|CARGO_TARGET_DIR=...| BUILD[cargo build]
    end

    subgraph "CI / Gates (G1-G8)"
        BUILD --> G1[cargo check --workspace]
        G1 --> G2[cargo test --workspace]
        G2 --> G3[Disk free >= 1.5GB]
        G3 --> G4[Docs count >= 14]
        G4 --> G5[Cross-refs valid]
        G5 --> G6[cargo fmt --check]
        G6 --> G7[cargo clippy -D warnings]
        G7 --> G8[cargo build --release]
    end

    subgraph "Artifacts"
        G8 --> RELEASE[target/release/pitipiwpiw-app.exe<br/>< 10MB stripped]
        RELEASE --> DIST[Distribution<br/>Zip / installer]
    end

    subgraph "Runtime Dependency"
        DIST -.->|Requires| ZC_RUNTIME[Binary Pipipiw Core<br/>server Pintu Pipipiw]
    end
```

---

## 8. Configuration Management

```
Config Layers (priority high → low):
1. CLI args / env vars (runtime override)
2. PITIPIWPIW app config (app/config/pitipiwpiw.toml) — UI preferences
3. Pipipiw Core config (runtime/config/) — runtime behavior
4. Defaults (compiled-in)
```

**Hot-reload**: App writes config si inti → signals **Pintu Pipipiw** via POST /config/reload → modul config internal reload.

---

## 9. Security Boundaries

```mermaid
graph TB
    subgraph "Trusted: User Machine"
        APP[PITIPIWPIW] -->|Localhost only| GW[Client Pintu Pipipiw]
        GW -->|HTTP 127.0.0.1:42617| GATEWAY[Pintu Pipipiw]
    end

    subgraph "Pintu Pipipiw Exposes"
        GATEWAY -.->|REST API| EXT[External Tools<br/>(if explicitly enabled)]
    end

    classDef trusted fill:#1a1a2e,stroke:#0f0;
    classDef external fill:#2e1a1a,stroke:#f00;
    class APP,GW,GATEWAY trusted;
    class EXT external;
```

- **Pintu Pipipiw** default bind 127.0.0.1 only — no external exposure unless config changed
- **Kandang** (`:7420`) dan **Pipa** (`:3000`) juga local-first; **Buku Harian** append-only mode 0600
- No auth in Phase 1 (local-only); Phase 2+ add API keys
- App never stores credentials; BYOK via env vars only
- **Aturan Main**: tanpa aturan yang cocok, aksi ditolak

---

## 10. Extension Points (Future)

| Extension Point | Mechanism | Phase |
|-----------------|-----------|-------|
| Custom themes | `theme.rs` token swap | 2 |
| Plugin UI panels | Dynamic component registry | 2 |
| Remote Pintu Pipipiw | TLS + auth in gateway config | 2 |
| Multi-runtime | Runtime selector in header | 3 |
| Web target | Dioxus web build | 3 |
| Mobile | Dioxus mobile (experimental) | 3+ |

---

*Arsitektur ini adalah kontrak teknis. Perubahan butuh ADR (docs/adr/) dan approval.*
