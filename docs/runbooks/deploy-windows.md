# PITIPIWPIW — RUNBOOK: Deploy Windows

Tanggal: 2026-11-28  
Versi: 1.1  
Audience: Operator / user dengan akses lokal mesin Windows

---

## 1. Prasyarat

| Komponen | Versi | Cek |
|----------|-------|-----|
| Windows | 10 1809+ / 11 | WebView2 pre-installed |
| rustup + cargo | 1.96.0 (auto dari rust-toolchain.toml) | `cargo --version` |
| Git | 2.x | `git --version` |
| Disk bebas C: | ≥ 1.5 GB pre-build | `Get-PSDrive C` |
| Binari inti (Pipipiw Core) | v0.9.0 | `runtime\` build atau upstream release |

**Catatan PATH**: di Git Bash, cargo TIDAK ada di PATH — panggil `/c/Users/Hi/.cargo/bin/cargo.exe` atau set PATH.

---

## 2. Build Release

```powershell
cd C:\Users\Hi\Pitipiwpiw\app
$env:CARGO_TARGET_DIR = "C:\Users\Hi\Pitipiwpiw\app\dx-target"
cargo build --release
```

Output: `dx-target\release\pitipiwpiw-app.exe` (target ≤ 10 MB, strip=true, lto=thin).

**Gate**: G8 — ukuran + launch OK.

---

## 3. Build Inti (Opsional, jika perlu binary sendiri)

```powershell
cd C:\Users\Hi\Pitipiwpiw\runtime
$env:CARGO_TARGET_DIR = "C:\Users\Hi\Pitipiwpiw\app\dx-target"
cargo build --release -p zeroclaw-gateway
```

Catatan: `zeroclaw-gateway` adalah nama internal vendored — hanya boleh muncul sebagai file path di runbook developer ini. Atau pakai upstream release binary jika tersedia.

---

## 4. Deployment Steps

### 4.1 Siapkan folder deploy

```powershell
$deploy = "C:\Users\Hi\Pitipiwpiw\dist"
New-Item -ItemType Directory -Force $deploy
Copy-Item "app\dx-target\release\pitipiwpiw-app.exe" $deploy
# binari inti jika dibutuhkan:
# Copy-Item "app\dx-target\release\zeroclaw-gateway.exe" $deploy
```

### 4.2 Konfigurasi

1. `config\zeroclaw.toml` — bind 127.0.0.1 saja (default), port bebas. Server menolak origin non-loopback (ADR 0002).
2. Env vars untuk API keys (BYOK): `ZEROCLAW_PROVIDER_API_KEY=...` — JANGAN ditulis ke file. Token Kandang juga via env: `KANDANG_HUB_TOKEN`.
3. `app/config/pitipiwpiw.toml` (opsional) — URL Pintu Pipipiw, tema.

### 4.3 Jalankan

```powershell
# 1. Inti dulu
& "$deploy\zeroclaw-gateway.exe" --config "config\zeroclaw.toml"
# 2. Cek napas
curl http://127.0.0.1:PORT/api/v1/health
# 3. Jendela
& "$deploy\pitipiwpiw-app.exe"
```

Cek Napas di app harus hijau dalam 2 detik.

---

## 5. Autostart (Opsional)

- `shell:startup` shortcut ke `pitipiwpiw-app.exe` (start app saat login).
- Inti sebagai Windows Service ATAU scheduled task — jangan autostart dua instance.

---

## 6. Rollback

1. Stop app + inti.
2. Restore binary versi sebelumnya dari `dist\backup\<versi>\`.
3. Jalankan kembali; cek `/health`.

Binary stateless (config eksternal) — rollback aman.

---

## 7. Troubleshooting Cepat

| Gejala | Sebab umum | Aksi |
|--------|-----------|------|
| App launch lama / crash | WebView2 lama | Update WebView2 Runtime |
| "pintu tak terjangkau" terus | Inti mati / port salah | Cek `/health` via curl; cek port config |
| Request ditolak (origin) | Bind bukan loopback / origin non-loopback | Server hanya melayani 127.0.0.1 (ADR 0002) |
| 401 di Kandang | Bearer token hilang/salah | Set `KANDANG_HUB_TOKEN`; `/api/health` bebas token |
| Build gagal disk penuh | C: < 500 MB | Lihat [criteria.md G3](../criteria.md); hapus dx-target lama |
| dx-target hilang | Auto-cleaner user | Rebuild — bukan error |
| clippy gagal | lint baru | `cargo clippy` lihat output; `#[allow]` dengan alasan bila false positive |

---

## 8. Checklist Deploy

- [ ] Disk ≥ 1.5 GB
- [ ] `cargo build --release` sukses (exit 0)
- [ ] Binary ≤ 10 MB
- [ ] Inti `/health` = healthy
- [ ] Cek Napas hijau
- [ ] Backup versi lama ada sebelum replace

---

*Referensi: [debug-memory.md](./debug-memory.md) untuk debugging inti; [ADR 0002](../adr/0002-pitipiwpiw-identity-integration.md) untuk kontrak UI↔layanan.*
