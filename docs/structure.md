# PITIPIWPIW — STRUCTURE (Struktur Workspace & Konfigurasi Build)

Fondasi rumah: workspace nested, toolchain dipatok, disk dijaga.

Tanggal: 2026-11-28  
Versi: 1.1

---

## 1. Root Manifest — `Cargo.toml`

```toml
[workspace]
resolver = "2"
members = ["app"]
exclude = ["runtime"]

[profile.release]
lto = "thin"
strip = true
```

**Mengapa nested independent workspace?**
- Pipipiw Core (di `runtime/`, modul internal vendored) punya `[workspace.dependencies]` untuk 29 modul — mereplikasinya ke root rapuh (drift saat upstream update).
- `exclude = ["runtime"]` mencegah cargo root menyentuh runtime sama sekali.
- Keputusan final, terdokumentasi di [ADR 0001](./adr/0001-zeroclaw-dioxus-split.md) (nama file historis; isi memakai kosakata PITIPIWPIW).

---

## 2. Toolchain Pin — `rust-toolchain.toml`

```toml
[toolchain]
channel = "1.96.0"
components = ["clippy", "rustfmt"]
```

Perilaku:
- rustup auto-install `1.96.0-x86_64-pc-windows-msvc` saat cargo pertama dijalankan (terbukti di G1).
- Sistem punya rustc/cargo 1.100.0 di `C:\Users\Hi\.cargo\bin\` — pin memastikan konsistensi regardless host toolchain.
- `rustup show` dari bash TIDAK ditemukan (rustup tidak di PATH bash) — auto-install tetap terjadi via cargo.

---

## 3. App Manifest — `app/Cargo.toml`

```toml
[package]
name = "pitipiwpiw-app"
version = "0.1.0"
edition = "2024"

[dependencies]
dioxus = { version = "0.7.5", features = ["desktop"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
reqwest = { version = "0.12", features = ["json", "rustls-tls"] }
tokio = { version = "1", features = ["rt-multi-thread", "macros", "sync", "time"] }
anyhow = "1.0"
tracing = "0.1"
tracing-subscriber = "0.3"
```

**Keputusan dependency**:
- `dioxus 0.7.5` dari crates.io — BUKAN fork (main = 0.8.0-alpha.4 terlalu baru).
- `reqwest + rustls-tls` — hindari native-tls dependency (ringan, cross-platform).
- `edition 2024` — stabil sejak Rust 1.85, ok di 1.96.
- Tidak ada dependency ke crate internal vendored — kontrak REST saja (Dinding Identitas, architecture.md §0).

---

## 4. Dioxus Config — `app/dioxus.toml`

```toml
[application]
name = "PITIPIWPIW"
default_platform = "desktop"

[web.app]

[desktop]
title = "PITIPIWPIW"
width = 420
height = 320
resizable = true
```

Window config dasar; overlay flags (transparent, always-on-top) dikontrol runtime via `overlay.rs` (D3), bukan statis.

---

## 5. Sparse Checkout — `runtime/` (Pipipiw Core, modul internal vendored)

```
Mode: --no-cone (exclude-heavy)
Include: /* (semua)
Exclude: /demo /www /site /docs/book /research /spikes /perf
```

**Riwayat keputusan**:
1. Awalnya cone-mode include list → whack-a-mole: setiap `cargo check` menemukan member baru yang belum di-checkout (app referensi tray, tools/fill-translations, xtask, tests/fixtures/*).
2. Solusi final: `git sparse-checkout disable` → set `--no-cone '/*' '!/demo' ...` — exclude-heavy, semua member workspace ikut, hanya dir berat dibuang.
3. Hasil: 127 MB, `cargo check` 3 modul core = PASS.

**Kriteria member wajib ada** (semua modul internal vendored; daftar nama crate spesifik hanya di runbook developer):
- Semua library crates internal (24)
- `apps/{app referensi tray, app CLI, app relay}`
- `tools/fill-translations`
- `xtask`
- fixtures tests (log, plugins, root) jika direferensikan member

---

## 6. Target Directory Strategy

| Build | CARGO_TARGET_DIR | Lokasi | Ukuran kira-kira |
|-------|-----------------|--------|-----------------|
| app dev | `C:\Users\Hi\Pitipiwpiw\app\dx-target` | dx-target/debug | 400–500 MB |
| runtime check (modul internal vendored) | sama (shared) | dx-target/debug | +deps upstream |
| release | dx-target/release | strip+lto | binary ≤ 10MB |

**Peringatan**:
- Auto-cleaner startup user dapat menghapus dx-target — jika hilang: rebuild, bukan error.
- Budget post-build: free disk ≥ 500 MB (G3).
- Set env dengan Windows path di bash: `export CARGO_TARGET_DIR=/c/Users/Hi/Pitipiwpiw/app/dx-target` bekerja (terbukti `.rustc_info.json` terbentuk di `C:\Users\Hi\Pitipiwpiw\app\dx-target`).

---

## 7. `.gitignore` Penting

```gitignore
target/
runtime/target/
app/target/
dx-target/
.dx/
app/dist/
.env
.env.*
*.pem
*.key
node_modules/
```

---

## 8. VS Code — `.vscode/settings.json`

```json
{
  "rust-analyzer.check.command": "check",
  "editor.formatOnSave": true,
  "[rust]": { "editor.defaultFormatter": "rust-lang.rust-analyzer" }
}
```

rust-analyzer menggunakan root workspace (app saja) — modul internal vendored dianalisis terpisah jika dibuka sebagai folder tersendiri.

---

## 9. Folder Fungsional

| Folder | Isi | Kapan diisi |
|--------|-----|-------------|
| `scripts/` | Helper scripts (setup, clean) | saat pola berulang |
| `.github/workflows/` | CI G1-G8 | setelah gate lokal stabil |
| `docs/adr/` | Keputusan arsitektur bernomor | setiap keputusan material |
| `docs/runbooks/` | SOP operasional (satu-satunya tempat nama internal vendored boleh muncul, dengan catatan) | B13-B14 |
| `app/src/components/` | Komponen Dioxus | setelah D4 theme ready |

Manifest `docs/` saat ini (2026-11-30): **13 file .md di root docs/ + 4 ADR + 2 runbook = 19 file .md total** (`find docs -name "*.md" | wc -l`).

---

*Update file ini saat struktur berubah material; ADR untuk keputusan, graph.md untuk peta.*
