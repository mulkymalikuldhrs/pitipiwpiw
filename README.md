# PITIPIWPIW

Jendela desktop untuk Pipipiw Core — meong kecil yang nempel di layar, bersemangat jam 3 pagi, dan kadang benar.

**Status**: v0.1.0 — foundation selesai, Phase D (code skeletons) berjalan. Lihat [docs/_index.md](docs/_index.md).

---

## Apa Ini

- **Pipipiw Core** ("si inti"): mesin agent — memori, SOP graph, tool loop, provider. Checkout upstream di `runtime/`, pin v0.9.0 (tag `6c78ba5`).
- **Jendela utama** (folder `app/`): desktop app Windows (WebView2 via wry) — gateway client, dashboard Cek Napas, overlay.
- Integrasi murni lewat **Pintu Pipipiw** REST (`127.0.0.1:42617`). Tidak ada IPC, tidak ada dependency crate inti langsung. Keputusan: [docs/adr/0002](docs/adr/0002-pitipiwpiw-identity-integration.md).

## Fitur Jendela

| Mode | Arti |
|------|------|
| **Mode Tempel** | Overlay yang nempel di semua jendela, selalu paling atas |
| **Mode Tembus** | Klik lolos ke aplikasi di bawah overlay |
| **Izin Dulu** | Aksi berisiko berhenti sampai manusia pencet tombol "Boleh" / "Jangan" |

## Struktur

```
Pitipiwpiw/
├── app/        # jendela utama (workspace member)
├── runtime/    # Pipipiw Core v0.9.0 sparse checkout (workspace terpisah)
└── docs/       # dokumen inti (Bahasa Indonesia) — source of truth
```

## Quick Start

Prasyarat: Windows 10 1809+ (WebView2), Rust 1.96.0 (auto via `rust-toolchain.toml`), disk bebas ≥ 1.5 GB.

```powershell
# Build jendela utama
cd C:\Users\Hi\Pitipiwpiw\app
$env:CARGO_TARGET_DIR = "C:\Users\Hi\Pitipiwpiw\app\dx-target"
cargo build --release

# Cek crate si inti (workspace terpisah)
cd C:\Users\Hi\Pitipiwpiw\runtime
cargo check
```

Detail deploy: [docs/runbooks/deploy-windows.md](docs/runbooks/deploy-windows.md).

## Dokumentasi

Index lengkap: [docs/_index.md](docs/_index.md)

| Topik | Dokumen |
|-------|---------|
| Produk | [docs/prd.md](docs/prd.md) |
| Arsitektur | [docs/architecture.md](docs/architecture.md) |
| Kontrak API | [docs/specs.md](docs/specs.md) |
| Design system | [docs/design.md](docs/design.md) |
| Gates G1-G8 | [docs/criteria.md](docs/criteria.md) |
| Identitas & kosakata | [docs/persona.md](docs/persona.md) |

## Konvensi

- Bahasa dokumentasi: Indonesia. Kosakata: [docs/persona.md](docs/persona.md) — nama eksternal dilarang di docs/UI.
- Disk kritis: cek G3 sebelum build; `CARGO_TARGET_DIR` wajib explicit.
- Quality gates G1-G8 = kontrak (tidak boleh diturunkan diam-diam).

## Lisensi

MIT OR Apache-2.0 (dual, mengikuti kode upstream di `runtime/`).
