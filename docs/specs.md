# PITIPIWPIW — TEKNIS SPEC (Symbol Anchors & API Contracts)

Kontrak ini tidak bercanda. Judul boleh, isinya tidak.

Tanggal: 2026-11-28  
Versi: 1.1  
Status: Final

---

## 1. Tujuan

Dokumen ini mendefinis **kontrak API** antara PITIPIWPIW App (Dioxus) dan Pipipiw Core, plus **anchor simbol** riset dari kode internal v0.9.0 sebagai referensi implementasi.

Aturan penamaan (kontrak persona.md): semua komponen internal disebut dengan nama PITIPIWPIW. Simbol Rust di tabel anchor adalah **semantik riset** — kodenya ada di modul internal vendored yang tidak diubah dan tidak disebut namanya di docs user-facing (detail path hanya di runbook developer).

---

## 2. Symbol Anchors Pipipiw Core (v0.9.0, verified via sparse checkout — modul internal vendored)

### 2.1 Memory System

| Simbol internal (semantik) | Lokasi (modul internal vendored) | Signature/Surface | Keterangan |
|--------|--------|-------------------|-----------|
| Trait `Memory` | modul API core, bagian memory traits | 50+ method | Surface penuh untuk memory ops |
| `hybrid_merge` | modul memori, bagian vector | pub fn | Blend vector + keyword results |
| `blended_score` | modul memori, bagian rerank | pub fn | Final relevance score |
| Self-RAG pattern | modul agent loop (awal file) | `ToolLoop.injected_memory_preamble` semantik | Preamble injection point |

**Memory trait methods (subset penting)**:
```rust
// Entry management
async fn store(&self, entry: MemoryEntry) -> Result<EntryId>;
async fn get(&self, id: EntryId) -> Result<Option<MemoryEntry>>;
async fn delete(&self, id: EntryId) -> Result<()>;
async fn list(&self, filter: MemoryFilter) -> Result<Vec<MemoryEntry>>;

// Vector search
async fn search(&self, query: &str, top_k: usize) -> Result<Vec<ScoredEntry>>;
async fn search_vector(&self, embedding: Vec<f32>, top_k: usize) -> Result<Vec<ScoredEntry>>;

// Hybrid
async fn hybrid_search(&self, query: &str, top_k: usize, blend: f32) -> Result<Vec<ScoredEntry>>;

// Lifecycle
async fn compact(&self) -> Result<CompactionReport>;
async fn stats(&self) -> Result<MemoryStats>;
// ... 40+ more (surface penuh di modul API core, memory traits)
```

### 2.2 Providers

| Simbol internal (semantik) | Lokasi (modul internal vendored) | Signature | Keterangan |
|--------|--------|-----------|-----------|
| Router provider resolve | modul providers, bagian router (~line 600) | pub async fn resolve(...) | Routing decision logic |
| Reliable provider wrapper | modul providers, bagian reliable | struct + impl ModelProvider | Retry/fallback wrapper |
| Fusion (Phase D6) | modul providers, `fusion.rs` | NEW — skeleton dibuat | Multi-provider result fusion |
| RoutingStrategy (Phase D6) | modul providers, `routing_strategy.rs` | NEW — skeleton dibuat | Strategy pattern untuk routing |

### 2.3 Pintu Pipipiw (REST server internal)

| Simbol internal (semantik) | Lokasi (modul internal vendored) | Keterangan |
|--------|--------|-----------|
| Struct server (`Gateway` semantik) | modul Pintu Pipipiw, api.rs | Server instance |
| Shared state (`GatewayState` semantik) | modul Pintu Pipipiw, api.rs | Shared state (Arc) |
| MCP server (Phase D7) | modul Pintu Pipipiw, mcp_server.rs | NEW — skeleton dibuat |

### 2.4 Plugins & Tools

| Simbol internal (semantik) | Lokasi (modul internal vendored) | Keterangan |
|--------|--------|-----------|
| Host plugin (`PluginHost` semantik) | modul plugins, host.rs (343KB) | Registry, dynamic loading, sandbox |
| Tool call parsing | modul tool-call-parser | Multi-format parser |

### 2.5 SOP Graph

| Simbol internal (semantik) | Lokasi (modul internal vendored) | Keterangan |
|--------|--------|-----------|
| `SopGraph` | modul SOP graph, lib.rs | Graph structure, nodes, edges |
| Execution state | sama | Per-node state tracking |

### 2.6 Runtime & Spawn

| Simbol internal (semantik) | Lokasi (modul internal vendored) | Keterangan |
|--------|--------|-----------|
| Service lifecycle | modul runtime, service | `SERVICE_STOP_TIMEOUT` (10s) |
| Docker runtime | modul config, platform/docker (~line 32) | `DockerRuntime.resolved_launcher` |
| Native runtime | modul config, platform/native (~line 293) | `NativeRuntime.resolved_shell` |
| Tray pattern | app referensi internal, bagian tray | `setup_tray` — reference untuk overlay.rs Phase D3 |

---

## 3. REST API Contract (Pintu Pipipiw :42617 → PITIPIWPIW App)

Base URL: `http://127.0.0.1:42617/api/v1`

### 3.1 Health (**Cek Napas**)

```
GET /health
Response 200:
{
  "status": "healthy" | "degraded" | "unhealthy",
  "version": "0.9.0",
  "uptime_seconds": 12345,
  "components": {
    "memory": "ok",
    "providers": "ok",
    "plugins": "ok"
  }
}
```

Polling: UI melakukan **Cek Napas** tiap 5 detik, request timeout 2s.

### 3.2 Agents

```
GET /agents
Response 200:
{
  "agents": [
    {
      "id": "agent-uuid",
      "name": "default",
      "status": "idle" | "running" | "stopped",
      "last_heartbeat": "2026-11-27T12:00:00Z",
      "memory_usage_mb": 123.4
    }
  ]
}

POST /agents/{id}/spawn
Body: {"config_override": {...}}
Response 202: {"ticket": "spawn-ticket-uuid"}

POST /agents/{id}/stop
Response 200: {"stopped": true}
```

### 3.3 Memory

```
GET /memory/stats
Response 200:
{
  "total_entries": 1234,
  "vector_dim": 768,
  "hybrid_config": {"vector_weight": 0.7, "keyword_weight": 0.3},
  "index_size_mb": 45.6
}

POST /memory/search
Body: {"query": "...", "top_k": 10, "blend": 0.5}
Response 200:
{
  "results": [
    {"id": "...", "score": 0.95, "content": "...", "metadata": {...}}
  ]
}

GET /memory/entries/{id}
DELETE /memory/entries/{id}
POST /memory/compact
```

### 3.4 Tools

```
GET /tools
Response 200:
{
  "tools": [
    {"name": "web_search", "schema": {...}, "last_invoked": "...", "invocations": 42}
  ]
}

POST /tools/{name}/invoke
Body: {"params": {...}, "timeout_ms": 30000}
Response 200: {"result": {...}}
Response 408: {"error": "timeout"}
Response 500: {"error": "execution_failed", "detail": "..."}

GET /tools/history?limit=50
```

### 3.5 SOP Graph

```
GET /sop/graph
Response 200:
{
  "nodes": [{"id": "n1", "type": "start", "label": "..."}],
  "edges": [{"from": "n1", "to": "n2", "condition": "always"}],
  "active_path": ["n1", "n2", "n3"],
  "node_states": {"n1": "completed", "n2": "running"}
}

POST /sop/execute
Body: {"graph_id": "...", "entry_node": "n1"}
```

### 3.6 Config

```
GET /config
PUT /config
POST /config/reload
Response 200: {"reloaded": true, "errors": []}
```

### 3.7 Izin Dulu (via Pipa :3000)

```
POST http://127.0.0.1:3000/approvals
Body: {"action": "...", "risk": "low|medium|high", "context": {...}}
Response 202: {"approval_id": "..."}

GET http://127.0.0.1:3000/approvals/{id}
Response 200: {"state": "pending" | "approved" | "rejected", "decided_by": "human"}

Decision diteruskan Kandang (:7420) ke antrian; keputusan dicatat di Buku Harian (append-only, 0600).
```

### 3.8 Kandang (:7420)

Control plane: menerima policy **Aturan Main** (first-match-wins), jadwal, misi, dan menulis **Buku Harian**. Tidak melayani UI langsung; UI berkomunikasi dengan Pintu Pipipiw dan Pipa saja.

---

## 4. Error Response Contract (Semantik Uniform)

```json
{
  "error": {
    "code": "NOT_FOUND | INVALID_PARAM | TIMEOUT | EXECUTION_FAILED | INTERNAL",
    "message": "human-readable",
    "detail": "optional technical detail",
    "trace_id": "uuid (for log correlation)"
  }
}
```

HTTP status mapping:
- 400 INVALID_PARAM
- 404 NOT_FOUND
- 408 TIMEOUT
- 500 EXECUTION_FAILED / INTERNAL
- 503 UNHEALTHY (Pintu Pipipiw hidup, si inti down)

Pesan error user-facing memakai suara PITIPIWPIW (persona.md §Suara kode), contoh: `"pintu tak terjangkau. si inti tidur? (gateway offline)"` — tetap menyertakan HTTP status, context, dan saran aksi.

---

## 5. Rust Types — Shared Contract

PITIPIWPIW App side (app/src/gateway.rs) mirror types dari si inti:

```rust
// app/src/gateway.rs
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthResponse {
    pub status: HealthStatus,
    pub version: String,
    pub uptime_seconds: u64,
    pub components: HashMap<String, ComponentStatus>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HealthStatus { Healthy, Degraded, Unhealthy }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Agent {
    pub id: String,
    pub name: String,
    pub status: AgentStatus,
    pub last_heartbeat: Option<String>,
    pub memory_usage_mb: Option<f32>,
}

// ... dst sesuai section 3
```

**Prinsip**: Types di app adalah *mirror subset* — tidak ada dependency langsung ke modul internal vendored. Ini menjaga isolation workspace, menghindari versi drift, dan menegakkan Dinding Identitas (lihat architecture.md §0).

---

## 6. Phase D Skeleton Contracts

### 6.1 D2 gateway.rs (app/src/gateway.rs) — client Pintu Pipipiw

```rust
pub struct GatewayClient { base_url: Url, http: reqwest::Client }
impl GatewayClient {
    pub fn new(base_url: impl Into<String>) -> Self; // default http://127.0.0.1:42617
    pub async fn health(&self) -> Result<HealthResponse>;
    pub async fn agents(&self) -> Result<Vec<Agent>>;
    pub async fn memory_search(&self, q: &str, top_k: usize) -> Result<Vec<ScoredEntry>>;
    pub async fn invoke_tool(&self, name: &str, params: serde_json::Value) -> Result<ToolResult>;
    pub async fn sop_graph(&self) -> Result<SopGraphResponse>;
    pub async fn reload_config(&self) -> Result<()>;
}
```

### 6.2 D3 overlay.rs — Mode Tempel & Mode Tembus

```rust
pub struct OverlayWindow;
impl OverlayWindow {
    pub fn toggle_always_on_top(window: &dioxus_desktop::tao::window::Window);
    pub fn set_transparent(window: &..., transparent: bool);
    pub fn set_clickthrough(window: &..., enabled: bool); // Mode Tembus: mouse pass-through
}
```

### 6.3 D4 theme.rs

```rust
pub struct Theme { pub bg: &'static str, pub fg: &'static str, pub accent: &'static str, pub muted: &'static str, pub border: &'static str, pub surface: &'static str }
pub const DARK_WARM_MONO: Theme = Theme { ... }; // design.md tokens, accent #d97706
pub fn css_vars(t: &Theme) -> String;
```

### 6.4 D5 self_rag.rs (modul memori internal vendored)

```rust
pub struct SelfRagConfig { pub enabled: bool, pub top_k: usize, pub blend: f32, pub min_score: f32 }
pub async fn injected_memory_preamble(mem: &dyn Memory, query: &str, cfg: &SelfRagConfig) -> Result<String>;
#[cfg(test)] mod tests { ... } // unit test wajib
```

### 6.5 D6 fusion.rs + routing_strategy.rs (modul providers internal vendored)

```rust
// fusion.rs
pub struct FusionInput { pub candidates: Vec<(ProviderId, ModelResponse, f32)> }
pub fn fuse(input: FusionInput, strategy: FusionStrategy) -> ModelResponse;

// routing_strategy.rs
pub trait RoutingStrategy: Send + Sync {
    fn resolve(&self, ctx: &RoutingContext) -> ProviderId;
}
pub struct CheapestFirst; pub struct LowestLatency; pub struct HighestQuality;
```

### 6.6 D7 mcp_server.rs (modul Pintu Pipipiw internal vendored)

```rust
pub struct McpServer { state: Arc<GatewayState> }
impl McpServer {
    pub fn new(state: Arc<GatewayState>) -> Self;
    pub async fn serve(self, listener: tokio::net::TcpListener) -> Result<()>;
}
```

---

## 7. Acceptance Criteria per Skeleton

| Skeleton | Cargo check | Unit test | Integration |
|----------|-------------|-----------|-------------|
| D2 gateway.rs | `-p pitipiwpiw-app` | type roundtrip | live Pintu Pipipiw :42617 (manual) |
| D3 overlay.rs | `-p pitipiwpiw-app` | — | visual (manual) |
| D4 theme.rs | `-p pitipiwpiw-app` | css_vars snapshot | visual |
| D5 self_rag.rs | modul memori | unit test self_rag | manual w/ live memory |
| D6 fusion+routing | modul providers | unit test fusion, routing | manual |
| D7 mcp_server | modul Pintu Pipipiw | — | manual w/ MCP client |

---

*Spec ini adalah kontrak API. Break changes butuh versi bump + ADR.*
