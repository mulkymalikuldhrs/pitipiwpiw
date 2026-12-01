# PITIPIWPIW

> Meong kecil yang nempel di layar. Bersemangat jam 3 pagi. Kadang benar.

**PITIPIWPIW** adalah jendela desktop untuk mesin agent personal — dibangun sebagai antarmuka human-in-the-loop: agent yang bekerja di latar tetap *terjangkau* lewat pill "Gundukan", dan setiap aksi berisiko berhenti sampai manusia menekan tombol.

**Status**: v0.1.5 — rilis Windows pertama: `dist/pitipiwpiw-0.1.5-win-x64.exe` + `.sha256`. Gundukan pill, studio, Izin Dulu, Mode Tempel, Mode Tembus, Denyut v0, alamat layanan yang bisa diatur (CLI/UI/config), UI dua bahasa (ID/EN), katalog skills/plugin read-only, dan klien MCP stdio (simpan + uji + daftar tool). Lihat [docs/_index.md](docs/_index.md).

## Kenapa Ada

Mesin agent yang bekerja sendirian itu menakutkan: tidak terlihat, tidak bisa dihentikan, dan diam-diam memutuskan. PITIPIWPIW membalik kontraknya:

1. **Agent tetap terjangkau** — pill 320×48 top-center (Gundukan) selalu hidup; jendela penuh dipanggil hanya saat dibutuhkan.
2. **Aksi berisiko butuh izin** — approval flow *Izin Dulu*: agent berhenti, pill menampilkan apa yang mau dia lakukan (target + action + hash), manusia memutuskan `Boleh` / `Jangan`.
3. **Fail-closed** — klien menolak mengirim ke origin non-loopback sebelum server sempat menolak; token hanya lewat env, tidak pernah di file.

## Arsitektur

```
┌─────────────────┐   REST :42617   ┌──────────────────┐
│  app/ (Rust,    │ ───────────────►│  Pintu Pipipiw    │
│  Dioxus+wry)    │                 │  (gateway inti)   │
│  Gundukan pill  │                 └──────────────────┘
└───────┬─────────┘
        │ Bearer + x-duct-actor, REST :7420
        ▼
┌─────────────────────────────┐
│  Kandang (control plane)    │  approval queue, Aturan Main,
│  /api/approvals + /api/status│  jadwal, Buku Harian
└─────────────────────────────┘
```

| Komponen | Peran |
|----------|-------|
| **Pipipiw Core** ("si inti") | Mesin agent: memori, SOP graph, tool loop, provider |
| **Pintu Pipipiw** | Gateway REST `127.0.0.1:42617` — satu-satunya pintu ke inti |
| **Kandang** | Control plane `127.0.0.1:7420` — approval, policy, jadwal |
| **Pipa** | Hub konektor A2A/MCP (:3000) — relay, bukan jalur approval |
| **app/** | Desktop app Windows (WebView2 via wry) — Gundukan, dashboard, Izin Dulu |

Integrasi murni lewat REST lokal + loopback fail-closed. Keputusan arsitektur: [docs/adr/0002](docs/adr/0002-pitipiwpiw-identity-integration.md).

## Fitur

| Fitur | Status | Arti |
|-------|--------|------|
| **Gundukan** | ✅ E1+E-vis | Pill 320×48 top-center, selalu-hidup; `Buka Studio` melepas clip ke dashboard 480×640; `Kembali ke Gundukan` meng-clip ulang; menyembul 6px saat tersembunyi; diam saat fullscreen; opsi "nyamar sampai di-hover" (persist lokal) |
| **Izin Dulu** | ✅ E2 | Popup approval di pill: `Boleh` / `Jangan` → Kandang; 409 ditangani mulus |
| **Denyut** | ✅ E3 | Sinyal preferensi on-device (klik/dismiss/stop-asking) → `%APPDATA%\Pitipiwpiw\denyut.jsonl` |
| **Smart alarm** | 📋 E4 | Personalisasi dengan eval/self-learning |
| **Wawasan** | 📋 E5 | Ringkasan harian agent |
| **Mode Tempel** | ✅ | Toggle always-on-top pill (`Lepas Tempel` / `Mode Tempel`); state jendela mengikuti |
| **Mode Tembus** | ✅ | Klik lolos ke jendela bawah; aktif 10 detik lalu kembali otomatis |
| **Alamat layanan** | ✅ | Pintu Pipipiw & Kandang loopback-only via `--pintu-url`/`--kandang-url`, panel UI, atau `gundukan.json` |
| **Dua bahasa** | ✅ | Seluruh teks UI Indonesia/Inggris; toggle `ID`/`EN`, disimpan di `gundukan.json` |
| **Katalog skills/plugin** | ✅ | Read-only: `%APPDATA%\Pitipiwpiw\skills`, `~/.omp/agent/managed-skills`, `~/.agents/skills`, `%APPDATA%\Pitipiwpiw\plugins`; daftar + jumlah di Studio |
| **Klien MCP** | ✅ | `mcp.json` (`nama`, `perintah`, `args`) → handshake `initialize`/`tools/list`, watchdog 10 dtk, uji per server dari UI |

## Quick Start

Prasyarat rilis: Windows 10 1809+ dengan WebView2. Untuk build dari sumber: Rust 1.96.0 (pin otomatis via `rust-toolchain.toml`) dan disk bebas ≥ 500 MB.

```powershell
git clone https://codeberg.org/mulkymalikuldhr/pitipiwpiw.git  # sumber utama
# mirror: https://gitlab.com/mulkymalikuldhr/pitipiwpiw
cd pitipiwpiw\app

# Cargo butuh target dir terpisah (repo berisi runtime/ sebagai workspace lain)
$env:CARGO_TARGET_DIR = "$PWD\dx-target"
cargo run -p pitipiwpiw-app
```

App jalan tanpa inti: Cek Napas menampilkan "pintu tak terjangkau" — itu normal; Gundukan tetap hidup.

### Variabel lingkungan

| Variabel | Untuk |
|----------|-------|
| `KANDANG_HUB_TOKEN` | Bearer token Kandang (approval, E2+) |
| Provider API key | via env saja — lihat [runbook deploy](docs/runbooks/deploy-windows.md) |

Token tidak pernah masuk file, tidak pernah dikommit.

## Struktur

```
pitipiwpiw/
├── app/        # jendela desktop (workspace member): main.rs, overlay.rs, gateway.rs
├── runtime/    # Pipipiw Core checkout upstream (workspace terpisah, gitignored)
└── docs/       # 21 dokumen Bahasa Indonesia — source of truth
```

## Dokumentasi

Index lengkap: [docs/_index.md](docs/_index.md)

| Topik | Dokumen |
|-------|---------|
| Produk & PRD | [docs/prd.md](docs/prd.md) |
| Arsitektur | [docs/architecture.md](docs/architecture.md) |
| Kontrak API (Pintu + Kandang) | [docs/specs.md](docs/specs.md) |
| ADR (keputusan) | [docs/adr/](docs/adr/) — 0001..0006 |
| Design system | [docs/design.md](docs/design.md) |
| Quality gates G1-G8 | [docs/criteria.md](docs/criteria.md) |
| Identitas & kosakata | [docs/persona.md](docs/persona.md) |
| Rencana kerja | [docs/todo.md](docs/todo.md) |

## Development

```powershell
# Gates (dari app/)
cargo check -p pitipiwpiw-app
cargo clippy -p pitipiwpiw-app -- -D warnings
cargo fmt --all --check
cargo test -p pitipiwpiw-app   # 39 test: gateway 14, alamat 6, prefs 6, denyut 4, overlay 2, katalog 3, mcp 3, bahasa 1
```

Konvensi: dokumentasi Bahasa Indonesia, kosakata persona di [docs/persona.md](docs/persona.md), quality gates G1-G8 = kontrak yang tidak boleh diturunkan diam-diam. Kode upstream di `runtime/` tidak dimodifikasi.

## Lisensi

MIT — [LICENSE](LICENSE). Kode upstream di `runtime/` mengikuti lisensinya sendiri.
