# CLAUDE.md — Instruksi Agent Lokal (Proyek PITIPIWPIW)

Tanggal: 2026-11-28

---

## Konteks Proyek (WAJIB Baca)

1. **[docs/persona.md](docs/persona.md)** — identitas, tabel pemetaan istilah, aturan humor
2. **[SOUL.md](SOUL.md)** (= docs/soul.md) — identitas, preferensi, batasan
3. **[AGENTS.md](AGENTS.md)** (= docs/agents.md) — panduan kerja agents, constraint kritis
4. **[docs/_index.md](docs/_index.md)** — peta dokumentasi
5. **[docs/criteria.md](docs/criteria.md)** — gates G1-G8 (kontrak quality)
6. **[docs/specs.md](docs/specs.md)** — kontrak API + skeleton contracts

## Fakta Lingkungan (verified, jangan ditanya ulang)

- **Disk**: C: ~7 GB bebas (2026-12-02). Cek G3 SEBELUM build apapun.
- **Cargo**: `/c/Users/Hi/.cargo/bin/cargo.exe` (TIDAK di PATH bash). Toolchain pin 1.96.0 via rust-toolchain.toml (auto-install MSVC).
- **CARGO_TARGET_DIR**: set `C:/Users/Hi/Pitipiwpiw/app/dx-target` (Windows path). dx-target bisa dihapus auto-cleaner user → rebuild, bukan error.
- **Python**: `C:\Python314\python.exe` (tidak ada `python3`).
- **Git**: sslVerify=true. Pin v0.9.0 tag `6c78ba5` di `runtime/` — jangan pull/merge tanpa instruksi.
- **Runtime sparse checkout**: `--no-cone` exclude-heavy (`!/demo !/www !/site !/docs/book !/research !/spikes !/perf`) — jangan switch ke cone mode.
- **Workspace**: root members=["app"] exclude=["runtime"]. Runtime = workspace sendiri (29 crates). Jangan replikasi workspace.dependencies upstream.
- **Protected paths**: ~/.omp, ~/.t3, ~/workspace-alat-sistem, AppData/Roaming/npm, AppData/Roaming/Python, ~/.bun, C:/Python314.

## Identitas & Kosakata (WAJIB)

- Docs, komentar kode, dan UI memakai istilah persona (`docs/persona.md`): **Pipipiw Core** (mesin agent), **Pintu Pipipiw** (gateway REST `:42617`), **Kandang** (control plane), **Pipa** (hub konektor), **Mode Tempel** (overlay), **Mode Tembus** (click-through), **Izin Dulu** (approval), **Aturan Main** (policy), **Buku Harian** (audit), **Cek Napas** (health).
- Nama eksternal lama DILARANG di output apa pun.
- Direktori `runtime/` = checkout upstream: kode tidak diubah, namanya tidak disebut di docs user-facing (sebut "Pipipiw Core"; path internal hanya di runbook developer dengan catatan "nama internal vendored").

## Aturan Kerja

- **Bahasa dokumen**: Indonesia.
- **Style**: antislop — kalimat pendek, tabel > paragraf, tanpa frasa AI generik, tanpa emoji di UI/docs teknis. Humor maksimal 1 per blok, tidak di docs kritis.
- **UI**: 1 aksen, tanpa gradient default, motion = feedback saja. Token: docs/design.md.
- **Skeleton code**: ikuti signature di docs/specs.md §6. Verifikasi `cargo check -p <crate>` per file.
- **Upstream warnings** (dead-code docker.rs/native.rs/SERVICE_STOP_TIMEOUT): abaikan, jangan fix.
- **Claim = bukti**: setiap "selesai" disertai command + exit code. Tanpa bukti = [BELUM VERIFIKASI].
- **Skill prioritas**: ponytail, caveman, antislop-*, headroom, spec-driven-development, constraint-driven-development.

## Anti-Pattern

- Nama eksternal lama di docs/UI/komentar
- Emoji di UI/dokumen teknis; gradient; multi-aksen
- Patch file upstream `runtime/`
- Build tanpa cek disk
- Symlink di root (Windows butuh admin) — pakai copy
- Menurunkan criteria G1-G8 tanpa approval

## Skills untuk Agent

Lihat AGENTS.md §6. Hook pre-commit yang direncanakan: fmt --check, clippy -D warnings, check --workspace.
