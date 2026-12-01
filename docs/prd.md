# PITIPIWPIW — PRD (Product Requirements Document)

Kucing garong butuh jendela juga. Ini jendelanya.

Tanggal: 2026-11-28  
Versi: 1.2  
Status: Final (disetujui via blueprint plan); v1.2 menambah FR-9..FR-12 antarmuka proaktif & personalisasi ([ADR 0003](./adr/0003-antarmuka-proaktif-dan-personalisasi.md))

---

## 1. Ringkasan Produk

**PITIPIWPIW** = Desktop UI (Dioxus 0.7) + Headless Runtime (**Pipipiw Core** v0.9.0 pinned) untuk agentic engineering workspace.

**Visi**: Memberikan interface desktop yang ringan, cepat, dan dapat diperluas untuk mengelola, memonitor, dan berinteraksi dengan **Pipipiw Core** secara lokal — tanpa ketergantungan cloud, dengan full control pada user.

**Target user**: Developer/engineer yang membangun sistem agentic, butuh UI desktop native untuk development, debugging, dan monitoring runtime headless.

---

## 2. Problem Statement

- Pipipiw Core headless runtime powerful tapi tidak punya UI resmi untuk desktop
- App referensi internal (Tauri) terlalu berat, terikat satu ecosystem, tidak modular
- Perlu UI yang:
  - Ringan (< 10MB binary, < 50MB RAM idle)
  - **Mode Tempel** — overlay always-on-top untuk quick access
  - Embeddable **Pintu Pipipiw** REST client (typed)
  - Themeable (dark default, warm mono)
  - Compile-time verified (no runtime surprises)

---

## 3. User Personas

| Persona | Kebutuhan Utama |
|---------|-----------------|
| **Agent Engineer** | Quick spawn/monitor agent, lihat **Cek Napas**, inject memory, trigger tools |
| **Quant Researcher** | **Pintu Pipipiw** REST client untuk strategy execution, health check, position sync |
| **DevOps/Platform** | Debug memory, view logs, restart runtime, deploy-windows runbook access |

---

## 4. Functional Requirements

### FR-1: Desktop Window (PITIPIWPIW)
- [ ] Window 420×320 default, resizable, transparent background support
- [x] **Mode Tempel** toggle (Phase D3: overlay.rs; tombol pill `Lepas Tempel`/`Mode Tempel` — 2026-12-02)
- [ ] System tray integration (Phase D3, leverage pattern tray referensi internal)
- [ ] Frameless option untuk Mode Tempel

### FR-2: Pintu Pipipiw REST Client (Typed)
- [ ] `gateway.rs` — typed client untuk **Pintu Pipipiw** REST API (`:42617`)
- [ ] Endpoints: `/health`, `/agents`, `/memory`, `/tools`, `/sop`
- [ ] Auto-reconnect, exponential backoff, request/response logging
- [ ] Generated dari OpenAPI spec jika tersedia, manual types jika tidak

### FR-3: Health & Status Dashboard (**Cek Napas**)
- [ ] Real-time **Pintu Pipipiw** health (green/yellow/red indicator)
- [ ] Agent list: id, name, status, last heartbeat, memory usage
- [ ] Memory stats: total entries, vector dim, hybrid merge config
- [ ] Tool registry: available tools, schemas, last invocation

### FR-4: Memory Inspector (Phase D5+)
- [ ] Browse trait memori internal (50+ method surface, modul internal vendored)
- [ ] Vector search UI: query → blended_score results
- [ ] Self-RAG trace: injected_memory_preamble → retrieval → synthesis

### FR-5: Tool Invocation UI
- [ ] List tools dari agent loop / host plugin internal (modul internal vendored)
- [ ] Invoke dengan JSON params, show result/error
- [ ] History panel (last 50 invocations)

### FR-6: SOP Graph Visualizer
- [ ] Render graph SOP internal nodes/edges
- [ ] Highlight active path, show state per node
- [ ] Export mermaid/svg

### FR-7: Configuration Management
- [ ] Edit config Pipipiw Core (TOML) via UI
- [ ] Validate on save (schema check)
- [ ] Hot-reload signal ke runtime

### FR-8: Runbook Access
- [ ] Embedded docs/runbooks viewer (markdown render)
- [ ] Quick links: deploy-windows.md, debug-memory.md

### FR-9: Gundukan (Notch Pill) — [ADR 0003 §2]
- [ ] Pill 320×48 top-center saat jendela utama minimized; klik → restore
- [ ] Topmost + skip_taskbar + no-activate (`WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW` via Win32 FFI, terisolasi di overlay.rs)
- [ ] Isi pill: status Cek Napas, izin pending (Izin Dulu), notifikasi
- [ ] Auto-hide saat app fullscreen (`SHQueryUserNotificationState`)

### FR-10: Izin Dulu di Gundukan — [ADR 0003 §4, ADR 0002 §5]
- [ ] Popup izin tampil di pill; tombol `Boleh` / `Jangan` langsung dari pill

### FR-11: Denyut (Feedback Loop Personalisasi) — [ADR 0003 §3] — v0 tuntas 2026-12-01
- [x] Sinyal: klik/dismiss/stop-asking tiap sugesti → tabel preferensi lokal (on-device murni) — `app/src/denyut.rs`, JSONL `denyut.jsonl`; klik pill & Boleh/Jangan pill terikat; StopAsking menunggu UI (E4/E5)
- [ ] Smart alarm 3 lapis: quiet hours user → pola statistik (jam aktif) → gating ringan
- [ ] Epsilon eksplorasi 5% agar loop tidak bias
- [ ] /insight (Wawasan): render pola yang dipelajari, bisa diedit/di-reset user (legible & correctable)

### FR-12: Status Live di Pill — [ADR 0003 §4]
- [ ] "N agent jalan, M nunggu izin, K error" satu baris di pill
- [ ] Sparkline Cek Napas 1 jam terakhir

---

## 5. Non-Functional Requirements

| NFR | Target | Verifikasi |
|-----|--------|------------|
| **Binary size** | < 10 MB (release, stripped) | `cargo build --release` → `du -sh` |
| **RAM idle** | < 50 MB | `ps` / Task Manager |
| **Startup time** | < 2s cold, < 500ms warm | `time` measurement |
| **Disk budget** | Build artifacts ≤ 2 GB total | G3 gate: disk free ≥ 1.5 GB |
| **Compile gates** | G1-G8 all pass | CI pipeline |
| **Accessibility** | WCAG 2.2 AA (keyboard, screen reader) | axe-core / manual audit |
| **Theme** | Dark default, warm mono, 1 accent color | design.md tokens |
| **Motion** | Feedback only, respects `prefers-reduced-motion` | motion-foundations |
| **Dinding Identitas** | UI tidak pernah menyebut nama internal | audit UI string (lihat architecture.md §Dinding Identitas) |

---

## 6. Technical Constraints

- **Dioxus 0.7.5** (crates.io, stable) — bukan 0.8 alpha
- **Pipipiw Core v0.9.0 pinned** — sparse checkout, independent workspace
- **Rust 1.96.0** (rust-toolchain.toml)
- **MSVC toolchain** (Windows target)
- **No Tauri, no WebView2 dependency** — Dioxus desktop = WRY (WebView2) tapi managed by Dioxus
- **CARGO_TARGET_DIR** harus explicit Windows path untuk avoid bash path mangling
- **Nama internal vendored tidak boleh muncul di UI** (kontrak persona.md; exception hanya runbook developer)

---

## 7. Out of Scope (Phase 1)

- Multi-window / tabbed interface
- Plugin marketplace / remote plugin install
- Cloud sync / multi-device
- Live trading / capital deployment (QNA separate)
- Mobile / web target
- Tauri migration

---

## 8. Success Metrics (Launch Criteria)

- [ ] G1-G8 all green
- [ ] Binary runs on clean Windows 10/11 tanpa install tambahan
- [ ] **Cek Napas** **Pintu Pipipiw** passes against running Pipipiw Core
- [ ] Memory inspector shows live data dari running instance
- [ ] Tool invocation works end-to-end
- [ ] Disk usage ≤ budget after clean build
- [ ] Zero `cargo clippy` warnings (except upstream allow-list)

---

## 9. Risks & Mitigations

| Risk | Likelihood | Impact | Mitigasi |
|------|------------|--------|----------|
| Dioxus 0.7 desktop breaking changes | Low | High | Pin 0.7.5, test early, vendor if needed |
| API Pipipiw Core drift dari v0.9.0 | Medium | High | Pin tag, sparse checkout locked, integration test |
| Disk space exhaustion mid-build | High | Blocker | Pre-build cleanup, CARGO_TARGET_DIR monitoring, G3 gate |
| MSVC toolchain missing | Low | High | rust-toolchain.toml auto-install, CI verifies |
| WRY/WebView2 not present | Low | Medium | Windows 10 1809+ includes it; document requirement |
| Pill menimpa fullscreen (game/presentasi) | Medium | Medium | Gate `SHQueryUserNotificationState` (ADR 0003 §2) |
| Dioxus 0.7 tak expose `set_ignore_cursor_events`/no-activate | High | Low | Win32 FFI kecil terisolasi `#[cfg(windows)]` di overlay.rs (ADR 0003 §5) |
| Personalisasi terasa creepy | Low | High | Prinsip legible: pola bisa dilihat/edit/reset via Wawasan; on-device murni (ADR 0003 §3.3) |

---

## 10. Timeline & Milestones

| Phase | Deliverable | Target |
|-------|-------------|--------|
| A | Foundation (workspace, sparse, skeleton) | Done 2026-11-27 |
| B | 14 core docs | In progress |
| C | Root manifests | After B |
| D | Code skeletons (gateway, overlay, theme, self_rag, fusion, routing, mcp_server) | After C |
| G1-G8 | Compile gates | After D |
| E1-E5 | Gundukan + Denyut + Wawasan ([ADR 0003 §6](./adr/0003-antarmuka-proaktif-dan-personalisasi.md)) | Post G8 (E1-E2 bisa mulai bersamaan D3) |
| Launch | Binary distributable | Post G8 |

---

## 11. Dependencies

### Runtime (Pipipiw Core v0.9.0 — modul internal vendored)
- Modul **Pintu Pipipiw** (REST API `:42617`)
- Modul memori (trait memori, vector, self-RAG)
- Modul providers (router, fusion, routing strategy)
- Modul runtime (service, spawn)
- Modul plugins (host plugin, tool registry)
- Modul SOP graph

### App (PITIPIWPIW / Dioxus)
- dioxus 0.7.5 (desktop feature)
- reqwest 0.12 (rustls-tls)
- tokio 1 (rt-multi-thread)
- serde/serde_json
- tracing/tracing-subscriber

---

## 12. Acceptance Checklist (Definition of Done)

- [ ] Semua FR terimplementasi dan diverifikasi manual
- [ ] Semua NFR terukur dan pass
- [ ] G1-G8 green di CI
- [ ] Docs 14/14 complete dengan cross-refs valid
- [ ] Binary release artifact di `target/release/pitipiwpiw-app.exe` (< 10MB)
- [ ] CHANGELOG.md updated dengan versi 0.1.0
- [ ] SOUL.md reflects final state
- [ ] UI lolos audit **Dinding Identitas** (0 nama internal vendored muncul)
- [ ] Gundukan tampil saat minimize, hilang saat restore, tak muncul di fullscreen (FR-9)
- [ ] Preferensi personalisasi bisa dilihat, diedit, dan di-reset user (FR-11, prinsip legible)

---

*Dokumen ini adalah kontrak produk. Perubahan butuh approval user dan update versi.*
