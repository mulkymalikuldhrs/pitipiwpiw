# PITIPIWPIW — ACCEPTANCE CRITERIA & GATES (G1-G8)

Gerbang tidak tertawa. Angka di bawah adalah kontrak, bukan harapan.

Tanggal: 2026-11-28  
Versi: 1.1  
Status: Final

---

## 1. Prinsip

- Setiap gate punya **command verifikasi** yang bisa dijalankan ulang kapan pun.
- Gate GAGAL jika command exit code ≠ 0 atau kondisi terukur tidak terpenuhi.
- **Disk budget adalah gate pertama** karena kritis (C: ~1.5GB free).

---

## 2. Gate Definitions

### G1 — Compile Check (Workspace Penuh)

```bash
cd C:\Users\Hi\Pitipiwpiw\app
CARGO_TARGET_DIR=C:\Users\Hi\Pitipiwpiw\app\dx-target cargo check --workspace
# Exit code 0 = PASS
```

**Kriteria**: 0 error. Warnings dead-code internal vendored di runtime diabaikan (allow-list section 3).

**Bukti (sudah dieksekusi partial, 2026-11-27)**:
```
cargo check [3 modul core internal vendored: memori, providers, runtime]
Finished `dev` profile target(s) in 10m 54s — 0 error, 2 warnings upstream
```
(Catatan: bukti dieksekusi langsung pada workspace `runtime/` — nama crate internal vendored tidak dicantumkan di dokumen ini; command persisnya ada di runbook developer.)

### G2 — Unit Tests

```bash
cd C:\Users\Hi\Pitipiwpiw\app
CARGO_TARGET_DIR=... cargo test --workspace
# Exit code 0, semua test pass
```

**Kriteria**:
- `pitipiwpiw-app` tests pass — **21 test (2026-12-02)**: 10 test gateway.rs (loopback IPv4/IPv6/localhost diterima; `LOCALHOST` ternormalisasi; userinfo/scheme/`127.0.0.1.evil.com` ditolak; `is_valid_id`; `is_valid_tool_name`; konstanta aktor; parse 409 persona) + 6 test prefs.rs (mode idle default/roundtrip, JSON rusak, `fullscreen_stay`, tulis atomik tanpa sisa `.tmp`, file absen) + 4 test denyut.rs (serde roundtrip, snake_case, baris rusak, file absen) + 2 test overlay.rs (geometri region, lebar tetap)
- Kasus kontrak ADR 0004 (7 kasus, tabel §6 ADR 0004): request tanpa header aktor, Bearer salah/absen → 401, origin non-loopback (server+client), `approve` non-pending → 409 mulus, params hash mismatch, trust `exploratory` → `needs_you`, kill switch → "istirahat dipaksa" — dites dengan **mock server Kandang/Pipa**, ditambahkan bertahap di fase G2 berikutnya
- Modul memori internal vendored tests pass termasuk `self_rag` (Phase D5)
- Modul providers internal vendored tests pass termasuk `fusion`, `routing_strategy` (Phase D6)

### G3 — Disk Budget

```bash
# Windows PowerShell:
Get-PSDrive C | Select-Object Used,Free
# Atau bash:
df -h /c
```

**Kriteria**: Free ≥ 1.5 GB SEBELUM build; Free ≥ 500 MB SESUDAH build penuh.

**Pre-build cleanup (sudah dieksekusi)**:
- [x] npm-cache cleaned (+538 MB recovered)
- [x] cargo registry cache trimmed (456→408 MB)
- [ ] Windows Update cache (butuh admin — skip in-session)
- [x] dx-target dihapus oleh auto-cleaner (bonus, +408 MB saat terjadi)

### G4 — Dokumentasi Lengkap

```bash
ls C:\Users\Hi\Pitipiwpiw\docs\*.md | wc -l  # ≥ 14
ls C:\Users\Hi\Pitipiwpiw\docs\adr\*.md      # ≥ 1 (0001)
ls C:\Users\Hi\Pitipiwpiw\docs\runbooks\*.md # ≥ 2
```

**Checklist 14 docs** (semua ada per 2026-12-02):
- [x] soul.md
- [x] prd.md
- [x] architecture.md
- [x] specs.md
- [x] design.md
- [x] criteria.md (this file)
- [x] agents.md (B7)
- [x] blueprint.md (B8 — copy dari blueprint plan)
- [x] graph.md (B9)
- [x] structure.md (B10)
- [x] adr/0001 (B11)
- [x] _index.md (B12)
- [x] runbooks/deploy-windows.md (B13)
- [x] runbooks/debug-memory.md (B14)

**Tambahan G4 (Dinding Identitas)**: audit string user-facing (UI + docs kecuali runbook developer) tidak boleh memuat nama internal vendored — lihat architecture.md §0.

### G5 — Cross-References Valid

```bash
grep -rn "](docs/" C:\Users\Hi\Pitipiwpiw\docs\ --include="*.md" | while read -r line; do
  # Extract path, verify exists
done
```

**Kriteria**: Tidak ada link `docs/...` atau `../...` yang broken antar dokumen.

### G6 — Format

```bash
cd C:\Users\Hi\Desktop\Pitipiwpiw\app && cargo fmt --all --check
# Exit code 0 = PASS; otomatis di .github/workflows/ci.yml
```

**Kriteria**: Zero diff. Jalankan `cargo fmt --all` jika fail, lalu re-check.

### G7 — Clippy

```bash
cd C:\Users\Hi\Pitipiwpiw\app
CARGO_TARGET_DIR=... cargo clippy --workspace -- -D warnings
# Exit code 0 = PASS
```

**Kriteria**: 0 warning di `app` crate. Upstream warnings di `runtime` diabaikan (bukan bagian lint gate app workspace).

### G8 — Release Build + Size Budget

```bash
cd C:\Users\Hi\Pitipiwpiw\app
CARGO_TARGET_DIR=... cargo build --release
ls -lh target/release/pitipiwpiw-app.exe  # atau dx-target/release/
```

**Kriteria**:
- Build success
- Binary size ≤ 10 MB (profile.release: lto=thin, strip=true di Cargo.toml root)
- Binary launch tanpa crash (manual smoke test)

---

## 3. Upstream Warning Allow-List (dari G1 evidence)

Berikut warnings kode internal vendored v0.9.0 yang DIABAIKAN (bukan bug kita):

| Warning | Lokasi (modul internal vendored) | Alasan |
|---------|--------|--------|
| `resolved_launcher` never read | modul config, platform/docker (~line 32) | Upstream dead code |
| `resolved_shell` never read | modul config, platform/native (~line 293) | Upstream dead code |
| `SERVICE_STOP_TIMEOUT` never used | modul runtime, service (~line 52) | Upstream dead code |

**Aturan**: Warnings ini TIDAK boleh di-fix di repo kita (upstream code, pin tag). Jika upstream release baru, cek apakah sudah fix. Detail path lengkap hanya di runbook developer ("nama internal vendored").

---

## 4. Final Definition of Done (All Gates)

- [x] G1: `cargo check --workspace` exit 0 — clippy `--all-targets` 2026-12-02 (0 error)
- [x] G2: `cargo test --workspace` exit 0, 0 failed — 21/21 (2026-12-02)
- [x] G3: Disk free ≥ 1.5 GB pre-build, ≥ 500 MB post-build — 12 GB bebas setelah build penuh
- [x] G4: 14 docs complete + ADR + 2 runbooks, audit Dinding Identitas lolos
- [x] G5: 0 broken cross-refs — skrip link internal 2026-12-02 (0 broken)
- [x] G6: `cargo fmt --check` exit 0
- [x] G7: `cargo clippy -- -D warnings` exit 0 (app workspace) — `--all-targets`
- [x] G8: release binary ≤ 10 MB, launch OK — 9.09 MB, jendela pill tampil (2026-12-02)

Semua gate harus PASS sebelum declare "PITIPIWPIW v0.1.0 ready".

---

## 5. Known Risks to Gates

| Gate | Risiko | Mitigasi |
|------|--------|----------|
| G1/G2/G8 | Disk penuh mid-build | G3 pre-check wajib; CARGO_TARGET_DIR ke drive yang sama tapi monitor; auto-cleaner user bisa hapus dx-target — rebuild selective |
| G1 | Member list whack-a-mole pada sparse checkout | Sudah solved: sparse-checkout `--no-cone` exclude-heavy (demo, www, site, docs/book, research, spikes, perf) |
| G7 | Dioxus macro false-positive lints | Allow via `#[allow(...)]` dengan comment alasan, bukan cap lints global |
| G8 | WebView2 tidak ada | Windows 10 1809+ pre-installed; dokumen requirement di README |

---

*Gate ini adalah kontrak quality. Tidak ada shortcut: skip gate = tidak selesai.*
