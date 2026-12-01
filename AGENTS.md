# PITIPIWPIW — Panduan Agent

Tanggal: 2026-11-28
Versi: 1.1

---

## 1. Konteks Wajib Sebelum Bekerja

Baca dalam urutan ini sebelum edit apapun:

1. `docs/persona.md` — identitas, tabel pemetaan istilah, aturan humor
2. `docs/soul.md` — preferensi user, batasan kerja
3. `docs/criteria.md` — G1-G8 gates, disk budget kritis
4. `docs/architecture.md` — dual workspace, crate map, aliran data
5. `docs/specs.md` — kontrak API, skeleton contracts
6. `docs/design.md` — token visual, antislop rules

**Jangan** minta user ulang fakta yang sudah ada di dokumen ini.

---

## 2. Identitas & Kosakata (WAJIB)

- Semua docs, komentar kode, dan UI memakai istilah persona dari `docs/persona.md`: **Pipipiw Core** (mesin agent), **Pintu Pipipiw** (gateway REST), **Kandang** (control plane), **Pipa** (hub konektor), **Mode Tempel**, **Mode Tembus**, **Izin Dulu**, **Aturan Main**, **Buku Harian**, **Cek Napas**.
- Nama eksternal lama DILARANG muncul di output apa pun.
- Direktori `runtime/` adalah checkout upstream. Nama crate `zeroclaw-*`, tipe Rust, dan kode di dalamnya TIDAK diubah. Di docs user-facing, sebut "Pipipiw Core"; path file internal hanya boleh di runbook teknis developer dengan catatan "nama internal vendored".
- ADR 0001 tetap berlaku: jendela utama tidak pernah depend crate inti, hanya lewat REST.

---

## 3. Constraint Kritis (JANGAN Dilanggar)

### 3.1 Disk
- C: bebas — ~7 GB (2026-12-02); build memakai `app/dx-target`.
- WAJIB cek disk (`df -h /c` atau PowerShell) sebelum build apapun.
- Set `CARGO_TARGET_DIR=C:/Users/Hi/Pitipiwpiw/app/dx-target` (Windows-style path) — `/c/...` TIDAK dikonversi otomatis oleh bash.
- User punya auto-cleaner startup yang bisa menghapus dx-target — jika hilang, itu bukan error; rebuild.

### 3.2 Protected Paths (JANGAN sentuh)
```
~/.omp
~/.t3
~/workspace-alat-sistem
~/AppData/Roaming/npm/node_modules
~/AppData/Roaming/Python
~/.bun
C:/Python314
```

### 3.3 Toolchain
- `python` = `C:\Python314\python.exe` (TIDAK ADA `python3`)
- Cargo/rustc: `/c/Users/Hi/.cargo/bin/cargo.exe` (PATH bash TIDAK memuat — panggil full path)
- Toolchain pin: 1.96.0 via `rust-toolchain.toml` (auto-install MSVC saat pertama)

### 3.4 Git
- `git sslVerify = true` — JANGAN dinonaktifkan.
- Pin v0.9.0 tag `6c78ba5` di `runtime/` — JANGAN pull/merge upstream tanpa instruksi eksplisit.
- Sparse checkout mode: `--no-cone` exclude-heavy (`!/demo !/www !/site !/docs/book !/research !/spikes !/perf`) — JANGAN switch ke cone mode.

---

## 4. Aturan Dokumentasi

- **Bahasa**: SEMUA dokumen di `docs/` wajib bahasa Indonesia.
- **Style**: antislop — kalimat pendek, tabel > paragraf bila membandingkan, tanpa frasa AI generik, tanpa emoji di UI/docs teknis. Humor maksimal 1 per blok dan tidak boleh di docs kritis (criteria, specs).
- **Cross-refs**: relatif (`./architecture.md`, `./adr/0001-....md`), verified G5.
- **Tidak ada klaim tanpa bukti**: jika belum dijalankan, tulis `[BELUM VERIFIKASI]`, bukan angka rekaan.
- Update `CHANGELOG.md` untuk setiap perubahan material.

---

## 5. Aturan Kode

### 5.1 Workspace Isolation
- Root workspace (`Cargo.toml`): members = ["app"] SAJA. `runtime` = exclude.
- JANGAN menambahkan `[workspace.dependencies]` yang mirror crate inti — runtime punya workspace sendiri.
- Dependency app: dioxus 0.7.5 (desktop), reqwest 0.12 (rustls), tokio 1, serde, tracing, anyhow.

### 5.2 Skeleton Contract (Phase D)
Implementasi SKELETON harus sesuai signature di `docs/specs.md` section 6:
- `app/src/gateway.rs` — typed REST client ke Pintu Pipipiw
- `app/src/overlay.rs` — Mode Tempel (transparent, always-on-top)
- `app/src/theme.rs` — design tokens dari design.md
- `runtime/crates/zeroclaw-memory/src/self_rag.rs` (vendored) + unit test
- `runtime/crates/zeroclaw-providers/src/{fusion,routing_strategy}.rs` (vendored)
- `runtime/crates/zeroclaw-gateway/src/mcp_server.rs` (vendored)

Setiap file: `cargo check -p <crate>` HARUS pass sebelum lanjut.

### 5.3 Upstream Code
- Warnings upstream (allow-list di criteria.md section 3): JANGAN di-fix.
- JANGAN refactor upstream crates. Skeleton files BARU saja di lokasi yang ditentukan.
- JANGAN modifikasi `runtime/Cargo.toml` workspace members.

---

## 6. Skills untuk Agents (Saat Bekerja di Repo Ini)

Prioritas gunakan:
1. **ponytail** — solusi terlazim yang bekerja; cegah over-engineering
2. **caveman** — jawaban langsung, tanpa filler
3. **antislop-*** — enforced di semua UI/prose
4. **headroom** — token budget awareness
5. **spec-driven-development** — baca spec sebelum koding
6. **constraint-driven-development** — G1-G8 adalah kontrak, jangan diturunkan diam-diam
7. **continuous-learning-v2** — capture pelajaran ke `docs/` bila pola berulang

Hindari: excessive subagents (user preferensi), dokumen boilerplate, re-audit berulang.

---

## 7. Alur Kerja Standar

```mermaid
graph LR
    A[Baca persona.md + docs] --> B{Perubahan apa?}
    B -->|Dokumen| C[Tulis .md Indonesia<br/>+ istilah persona + G5 check]
    B -->|Kode app| D[Edit app/src/<br/>cargo check -p pitipiwpiw-app]
    B -->|Skeleton runtime| E[Edit runtime/crates/...<br/>cargo check -p crate]
    C --> F[Gates terkait]
    D --> F
    E --> F
    F --> G[Update CHANGELOG.md]
    G --> H[Lapor hasil + bukti exit code]
```

**Aturan pelaporan**: Setiap claim harus disertai command + exit code + path bukti. Tanpa itu, status = `[BELUM VERIFIKASI]`.

---

## 8. Anti-Pattern (JANGAN)

- Membuat dokumen duplikat di luar `docs/` (root manifests = copy, bukan sumber baru)
- Menambah dependency tanpa alasan di PRD
- Emoji di file UI maupun dokumen teknis
- Merewrite kode upstream di `runtime/`
- Menyebut nama eksternal lama di output apa pun
- Build tanpa cek disk
- Claim "selesai" tanpa gate terkait PASS
- Mengubah bahasa dokumen ke Inggris
- Menghapus komentar/user work tanpa otorisasi eksplisit

---

## 9. Eskalasi

Kabari user SEBELUM bertindak bila:
- Perlu mengubah G1-G8 criteria (contract change)
- Perlu pull upstream baru (version bump Pipipiw Core)
- Disk < 500 MB dan cleanup aman sudah habis
- Ada konflik dengan protected paths
- Skeleton contract di specs.md tidak bisa dipenuhi karena API upstream berbeda

---

*File ini adalah kontrak kerja agents. Root `AGENTS.md` dan `CLAUDE.md` adalah copy — edit sumber di `docs/agents.md` lalu sinkronkan.*
