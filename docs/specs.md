# PITIPIWPIW — TEKNIS SPEC (Symbol Anchors & API Contracts)

Kontrak ini tidak bercanda. Judul boleh, isinya tidak.

Tanggal: 2026-11-28  
Versi: 1.2 (1.1 + Autonomy Contracts F1-F6 per ADR 0006)  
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

**Ruang lingkup Cek Napas**: endpoint ini mengukur kesehatan **Pintu Pipipiw** saja (status inti + komponen). Polling approval **Izin Dulu** adalah loop terpisah ke Kandang (lihat §6.2a) — kegagalan Kandang tidak boleh merusak indikator napas Pintu, dan sebaliknya.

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

### 3.7 Izin Dulu (kontrak Kandang :7420)

Sumber kebenaran: ADR 0004 §3.2. Antrian approval dimiliki **Kandang** — UI bicara langsung ke Kandang, tidak melalui Pintu Pipipiw. Pipa (:3000) hanya relay A2A/MCP; Pipa tidak melayani approval.

Client: `KandangClient` (app/src/gateway.rs) — `Authorization: Bearer $KANDANG_HUB_TOKEN` untuk semua `/api/*`, plus header `x-duct-actor: human:owner` (ADR 0002 §3.1-3.2). Origin non-loopback ditolak fail-closed di sisi klien (`assert_loopback`).

```
GET http://127.0.0.1:7420/api/approvals?status=pending
Response 200:
{
  "approvals": [
    {
      "id": "approval-uuid",
      "actor": "human:owner",
      "target": "...",
      "action": "...",
      "scope": "...",
      "params_hash": "sha256-hex",
      "status": "pending",
      "mission_id": "...",
      "created_at": "2026-11-30T12:00:00Z",
      "expires_at": "2026-11-30T12:05:00Z",
      "decided_at": null,
      "decided_by": null
    }
  ]
}

POST http://127.0.0.1:7420/api/approvals/{id}/approve    → tombol Boleh
POST http://127.0.0.1:7420/api/approvals/{id}/deny
Body: {"reason": "…"}                                    → tombol Jangan
Response 200: keputusan dicatat di Buku Harian (append-only, 0600).

Response 409: approval sudah diputuskan atau tempo habis.
```

**409 bukan error mentah.** UI memetakan 409 ke pesan persona: *"izin ini sudah diputuskan"* atau *"tempohnya habis"* — bukan teks HTTP (detail enum `DecisionError` di §6.2a).

**Binding yang harus ditampilkan jujur** (ADR 0004 §3.2): approval terikat `actor + target + action + scope + params_hash` — sekali pakai, ada tempo (`approvals_ttl_sec`), ganti satu parameter = batal. Pill menampilkan hash pendek (8 char pertama) + target + action, bukan "izinkan semuanya".

### 3.8 Kandang (:7420)

Control plane: menerima policy **Aturan Main** (first-match-wins), jadwal, misi, dan menulis **Buku Harian**. Melayani UI untuk approval Izin Dulu (§3.7) dan polling status FR-12; sisanya lewat Pintu Pipipiw dan Pipa.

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

### 6.2 D3/E1 overlay.rs — kontrak Gundukan (E1 terkomit, 2026-11-30)

E1 terkomit memakai **jendela utama yang di-morph** jadi pill (penyimpangan sementara dari ADR 0003 §2 — alasan dan jalan pulang di §6.2a). Kontrak aktif:

```rust
// app/src/overlay.rs
pub struct GundukanState {
    hwnd: isize,          // HWND jendela pill (E1: jendela utama)
    visible: AtomicBool,  // mode visible, dibaca thread hit-test
}
impl GundukanState {
    pub fn hwnd(&self) -> isize;
    pub fn is_visible(&self) -> bool;
    pub fn set_visible(&self, visible: bool); // SetWindowRgn: full pill vs strip 6px
}

pub struct Gundukan;
impl Gundukan {
    /// Morph jendela jadi pill 320x48 top-center + jalankan 2 thread daemon.
    pub fn attach(
        window: &dioxus_desktop::tao::window::Window,
        on_click: std::sync::mpsc::Sender<()>,
    ) -> std::sync::Arc<GundukanState>;
}
```

Komponen pendukung di modul yang sama (helper E1, tetap terpakai fase berikutnya):

| Simbol | Kontrak |
|--------|---------|
| `PILL_W=320, PILL_H=48, PEEK_H=6` | Dimensi pill + strip tersembunyi |
| `set_gundukan_style(hwnd)` | `WS_EX_NOACTIVATE \| WS_EX_TOOLWINDOW \| WS_EX_TOPMOST` |
| `set_pill_visible(hwnd, visible)` / `set_visible` | Region `SetWindowRgn` full pill vs strip 6px (pola Alice) |
| `assert_topmost(hwnd)` | Re-assert `HWND_TOPMOST` tanpa aktivasi (heartbeat tiap 2s — Windows bisa drop topmost bit) |
| `spawn_hit_test(state, on_click)` | Thread 100ms: kursor di rect pill + `GetAsyncKeyState(VK_LBUTTON)` **edge-detect** + `is_visible()` → kirim `()` lewat `Sender<()>`. **Tanpa koordinat** — klik = satu sinyal, keputusan aksi di penerima |
| `spawn_heartbeat(state)` | Thread 2s: `assert_topmost` berkala |
| `fullscreen_active()` | Gate `SHQueryUserNotificationState == QUNS_BUSY \| QUNS_RUNNING_D3D_FULL_SCREEN` — pill diam saat user game/presentasi |

Mode Tempel / Mode Tembus pindah jadi **sub-bagian helper** (`toggle_always_on_top`, `set_transparent`, `set_clickthrough`). `toggle_always_on_top` dipakai tombol pill (`Lepas Tempel`/`Mode Tempel`, 2026-12-02). `set_clickthrough` dipakai tombol `Mode Tembus` sejak 2026-12-02: aktif 10 detik (`TEMBUS_DETIK`) lalu revert otomatis, karena window click-through tidak bisa menerima klik untuk mematikan dirinya.

### 6.2b Kontrak E-visual — pola Oyenza (referensi studio.oyenza.com, MIT, native Rust tanpa web view)

Referensi notch "hidup" terverifikasi (riset 2026-12-01, semua pola di bawah terbukti di produksi):

| Pola Oyenza | Titik integrasi Pitipiwpiw | Kontrak |
|---|---|---|
| **Hidden until hover** — idle look jadi strip tak terlihat di tepi atas sampai pointer mendekat | E1 idle look | Mode idle baru `PILL_STRIP_INVIS`: region = strip 1-2px `SetWindowRgn`, alpha 0; hit-test area tetap lebar (pinned) agar hover mendeteksi; keluar = morph balik full pill. Opsi user (default: clock, bukan strip) |
| **Drag sepanjang tepi atas** (0.2.22+) — pill digeser kiri/kanan, posisi persist restart | E2b (saat window pill terpisah jadi) | Drag via `WM_NCHITTEST` return `HTCAPTION` di body pill; posisi disimpan config; "move to centre" sebagai reset. Tidak untuk E1 (window utama di-morph — drag akan memindah jendela utama penuh) |
| **Stays on top vs Hide di fullscreen** | E1 (sudah sejalan) | Validasi: gate `SHQueryUserNotificationState` kita = pola yang sama; tambahan: opsi user "tetap di atas" vs "sembunyi" (default sembunyi, sudah diimplementasi) |
| **Nothing runs while nothing moves** — render hanya saat event | Semua fase pill | Prinsip: heartbeat 2s hanya `SetWindowPos` topmost saat perlu; tanpa timer render per-frame |
| **Glass (screen-copy in-memory)** | Fase visual lanjut (opsional) | Prioritas rendah; cukup dicatat sebagai opsi tema |
| **Add-on off-by-default** (download on-demand, switch off = hapus file) | F1 skills (ADR 0006) | Konsep konvergen dengan lifecycle skill draft→promoted→deprecated |

**Tidak diadopsi**: Phone drop / paired phones (perlu service eksternal), AI usage tab (bukan scope), maskot karakter (persona Pitipiwpiw berbeda — Gundukan bukan maskot hewan).

**Status implementasi (2026-12-01, komit E-vis):**
- Hidden until hover: **terkomit** — `IdleMode::{Clock, StripInvis}` di `overlay.rs` (default `Clock`, sesuai kontrak). Strip 2px via `RegionMode::Invis` (`STRIP_INVIS_H=2`); thread `spawn_hover` poll 150ms: kursor masuk rect → region Full, keluar → Invis. Gate fullscreen aktif; popup Waiting tidak diganggu.
- Konflik Peek vs Invis tuntas: `set_visible` dan `set_pill_visible(hwnd, visible, mode)` 3-negasi — Cek Napas/fullscreen tidak lagi menimpa strip invis dengan Peek 6px; `sync_pill_dengan_main(hwnd, mode)` membawa mode dari `GundukanState::idle_mode()`.
- Drag top-edge: **tetap E2b** (kontrak §6.2c) — window utama di-morph, drag akan memindah jendela penuh.
- Verifikasi: check + clippy `-D warnings` + test 8/8 + fmt PASS (CI-grade; run visual menunggu sesi owner).
- Opsi user Clock↔StripInvis: **terkomit tahap 2** (2026-12-01, komit c98daa3) — `prefs.rs` `GundukanPrefs` persist lokal `%APPDATA%\Pitipiwpiw\gundukan.json` (on-device murni, ADR 0003 §3.3; file rusak/absen = default Clock no-panic). UI: checkbox "gundukan nyamar sampai di-hover" di jendela utama → `set_idle_mode` + save; mode tersimpan diterapkan saat attach. 3 test baru.
- Stays-on-top vs hide di fullscreen: default **sembunyi** sejak E1; opsi "tetap di atas" **terkomit tahap 3** (2026-12-01, komit 4f70888) — flag `fullscreen_stay` di `GundukanPrefs` (default false, `#[serde(default)]` kompatibel JSON lama) + checkbox di jendela utama + bypass gate Cek Napas (`fullscreen_active() && !prefs.fullscreen_stay`). Test 9/9. **E-vis tuntas**; sisa verifikasi visual owner.

### 6.2c Kontrak E2 — window pill terpisah + Izin Dulu popup

Kontrak fase E2 (belum diimplementasikan; sumber keputusan ADR 0003 §2, ADR 0004 §3.2-3.4):

**Window pill terpisah, satu event loop.** Pill dibuat via `DesktopService::new_window(dom, cfg) -> PendingDesktopContext` (dioxus-desktop 0.7.10, desktop_context.rs:141) — jendela kedua dalam event loop yang sama. **Larangan keras**: tidak ada `launch()` kedua, tidak ada `EventLoop::new_any_thread()` — keduanya panic di Windows (tao single-thread). Catatan: `new_window` async karena WebView2 tidak boleh bikin window dari dalam webview callback (threading model WebView2).

**Wajib restore morf E1.** E2 harus mengembalikan jendela utama ke bentuk normal (undo dari `Gundukan::attach`), urutan:
1. **Region**: `SetWindowRgn(hwnd, NULL)` — hapus region clip, area penuh kembali.
2. **Style**: hapus EX flags `WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TOPMOST` dari `GWL_EXSTYLE` (baca-modif-tulis, bukan overwrite).
3. **Size/decorations**: `set_decorations(true)`, `set_resizable(true)`, ukuran kembali ke default app (420×320, design.md §4).
4. **Posisi**: kembali ke posisi normal (bukan top-center y=0).

**Klik pill = restore penuh jendela utama.** Penerima sinyal `on_click` memanggil `set_minimized(false)` **lalu** `set_focus()`. `set_focus()` saja TIDAK meng-un-minimize (koreksi komentar main.rs:36 yang menyatakan "cukup fokuskan").

**Pill hilang saat jendela utama visible.** Kontrak ADR 0003 baris 37: pill hanya hidup saat jendela utama minimized; begitu main visible, pill disembunyikan.

**Popup approval & fokus.** Tombol Boleh/Jangan butuh fokus (window pill NOACTIVATE tidak bisa menerima klik UI yang butuh aktivasi). **Keputusan terkunci (owner)**: window pill BARU dibuat **tanpa `WS_EX_NOACTIVATE`** selama popup approval terbuka — pill boleh menerima fokus sejenak; saat popup tutup, style dikembalikan ke ekstile pill penuh. Hit-test koordinat (penambahan koordinat ke sinyal klik) hanya dicatat sebagai **fallback**, bukan pilihan utama.

**State machine pill.** `idle | working | waiting | done | error` (dari siklus run ala Orbit, ADR 0004 §2.3; ADR 0003 §4). **Pemegang kebenaran = signal Dioxus di komponen pill** — bukan `GundukanState` FFI. `GundukanState` hanya di-extend untuk `hwnd`/`visible` (kebutuhan thread hit-test/heartbeat), bukan state UI.

**Polling approval terpisah.** Data approval diambil dari `GET /api/status` Kandang (stats + pending_approvals + policy summary, satu endpoint untuk FR-12) dalam **loop coroutine terpisah dari Cek Napas**, interval 5 detik (ADR 0004 §3.4). Loop terpisah supaya kegagalan Kandang tidak merusak indikator napas Pintu Pipipiw.

**409 → `DecisionError`.** `KandangClient::approve/deny` mengembalikan enum:

```rust
pub enum DecisionError {
    SudahDiputuskan, // 409, approval sudah decided
    TempoHabis,      // 409, expires_at lewat
    Lain(String),    // 409 lainnya / body tak dikenal
}
```

Dipetakan dari HTTP status 409 + body. UI mapping: `SudahDiputuskan` → *"izin ini sudah diputuskan"*, `TempoHabis` → *"tempohnya habis"*, `Lain(msg)` → pesan persona + detail. Error jaringan/HTTP lain tetap jalur error biasa.

**UI popup Izin Dulu.** Popup muncul **di bawah pill**: pill tetap 320×48 top-center, popup 320×~120 persis di bawahnya. Isi popup: `target`, `action`, hash pendek (8 char pertama `params_hash`), `expires_at`, tombol **Boleh** / **Jangan** (kontrak persona). Detail visual: design.md §5.7.

### 6.3 D4 theme.rs

```rust
pub struct Theme { pub bg: &'static str, pub fg: &'static str, pub accent: &'static str, pub muted: &'static str, pub border: &'static str, pub surface: &'static str }
pub const DARK_WARM_MONO: Theme = Theme { ... }; // design.md tokens, accent #d97706
pub fn css_vars(t: &Theme) -> String;
```

### 6.3a E3 denyut.rs — kontrak Denyut v0 (terkomit 2026-12-01)

Feedback loop on-device murni (ADR 0003 §3). File JSONL append-only:
`%APPDATA%\Pitipiwpiw\denyut.jsonl`.

```rust
pub enum Sinyal { Klik, Dismiss, StopAsking } // snake_case di disk: "klik"|"dismiss"|"stop_asking"
pub struct EventDenyut { saat: u64 /*epoch detik*/, sinyal: Sinyal, kategori: String, konteks: String /*tanpa secrets*/ }
pub fn catat(sinyal: Sinyal, kategori: &str, konteks: &str); // append 1 baris; error=diam (no-panic)
pub fn baca_semua() -> Vec<EventDenyut>; // baris rusak dilewati
```

Binding aktif (main.rs): klik pill → `Klik`/`cek_napas`; tombol `Boleh` → `Klik`/`izin_dulu`+hash approval; `Jangan` → `Dismiss`/`izin_dulu`+hash. `StopAsking` tersedia, belum terikat UI (E4/E5). Konsumen: E4 (agregasi jam × kategori), E5 (render/reset). Koreksi user = hapus/edit file.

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

## 8. Autonomy Contracts (F1-F6, per ADR 0006)

Kontrak fase autonomy ekspansi. Semua skeleton di runtime vendored (pola D5-D7), modul baru saja — upstream tidak direfactor. Verifikasi build mengikuti keputusan D5-D7 (CI-only sampai disk lega).

### 8.1 F6 Self-Eval Gate (PRASYARAT SEMUA)
- Implementasi live mode di eval runner (modul eval internal vendored; sekarang replay-only).
- Kontrak: `eval_run(case) -> Verdict { Pass, Fail(reason), Inconclusive }`; agent memanggil sebelum klaim selesai; Inconclusive = jangan klaim.
- Self-eval tidak menurunkan G1-G8.

### 8.2 F1 Self-Writing Skills
- Dasar: SkillCreator/SkillImprover yang sudah ada (modul skills internal vendored).
- Gate: skill komit hanya bila ≥2 eksekusi sukses + evidence quote verbatim; komit = delta (bukan rewrite); counters helpful/harmful.
- Isolasi: skill self-authored = untrusted; tanpa pin content hash dilarang fetch URL eksternal; scope permission sama dengan skill eksternal; versioned git di data dir.
- Lifecycle: `skills/_draft/` → validated (≥N pakai) → promoted → deprecated (GC zero-use 28 hari, one-in-one-out budget katalog).

### 8.3 F3 Kompaksi Sadar
- Urutan: (1) masking/truncate output tool lama, (2) threshold event soft, (3) LLM summary keep-first+keep-last+middle.
- Invariant: preamble + kontrak Izin Dulu TIDAK PERNAH terkompasi; keputusan durable tinggal di ledger (8.5), bukan ringkasan; event log asli imutabel (view yang dikompres); `forgotten_event_ids` tercatat.
- Telemetri: event "sesi terkompaksi" tersedia untuk UI Gundukan (tampil, tidak diam).

### 8.4 F2 Memory Recall Tiga Jalur
- Jalur 1 blok inti selalu-in-context (cap ukuran per blok); Jalur 2 just-in-time read on-demand; Jalur 3 search sebelum model call (multi-signal: semantic+keyword+entity+temporal).
- Scoping wajib `agent_id/run_id` — memori lintas sesi tidak tercampur.
- Refleksi background (sleep-time) menulis ke blok inti via jalur yang sama dengan F5, bukan loop utama.

### 8.5 F5 Self-Modify Personality
- Personality edit = procedural memory: append kecil beratribusi (sumber + tanggal, ≥2 observasi) = otomatis; rewrite/reset/prune = Izin Dulu wajib.
- Decision ledger (SQLite): `rule, why, evidence, revisit_when, status(provisional→active→revised→retired), supersedes`; retired ditandai, tidak dihapus.
- Edit = patch bisa di-diff (git di data dir); cap baris personality file; revert menarik audit memori ikutan (drift guard, ADR 0006 §5).

### 8.6 F4 Delegasi Sub-Agent
- Star topology, agents-as-tools (stateless), definisi deklaratif (TOML/struct: nama, tools allowlist, prompt).
- Invariant: satu file = satu owner per task; hasil = serde schema tervalidasi sebelum diterima manager; hasil sub-agent → memory induk; sub-agent tidak pernah bicara langsung ke user (aksi berbahaya lewat Izin Dulu di manager).
- Fan-out paralel/DAG = fase lanjutan (prasyarat task list dependency + file locking), bukan F4 awal.

### 8.7 Acceptance Criteria per Fase F

| Fase | Check | Gate utama |
|------|-------|------------|
| F6 eval live | modul eval internal | verdict roundtrip + inconclusive tidak klaim |
| F1 skills | modul skills internal | 2-eksekusi gate + untrusted scope + delta-only komit |
| F3 kompaksi | modul agent internal | keep-first invariant + forgotten_event_ids |
| F2 recall | modul memory internal | 3 jalur injeksi + scoping test |
| F5 personality | modul agent internal | ledger roundtrip + Izin Dulu pada rewrite |
| F4 delegasi | modul subagent internal | schema-validated hasil + satu-owner |

---

*Spec ini adalah kontrak API. Break changes butuh versi bump + ADR.*
