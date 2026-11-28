# ADR 0002 — Identitas Penuh & Integrasi Tiga Layanan

Tanggal: 2026-11-28  
Status: Diterima  
Konteks: Rebrand total PITIPIWPIW + integrasi Kandang dan Pipa  
Memperpanjang: [ADR 0001](./0001-pemisahan-jendela-inti.md)

---

## 1. Keputusan Identitas

PITIPIWPIW adalah satu-satunya nama di UI dan docs. Titik. Runtime internal tidak dipanggil namanya; ia adalah **Pipipiw Core** — "modul vendored" tanpa identitas eksternal.

| Permukaan | Nama |
|-----------|------|
| UI, docs, log, pesan error | PITIPIWPIW / istilah persona.md |
| Runtime checkout `runtime/` | "modul vendored" / "si inti" — nama crate hanya boleh muncul sebagai file path di runbook developer, dengan catatan "nama internal vendored" |
| Binari hasil build | `pitipiwpiw-app.exe`; binari inti punya nama generic, bukan nama brand |

Alasan: satu identitas untuk user; nama internal hanya detail implementasi. Kalau vendored modul diganti suatu hari, user tidak melihat apa pun berubah. Anggap dia kucing garansi rahasia.

---

## 2. Arsitektur Integrasi Tiga Lapis

Tiga layanan berjalan sebagai proses terpisah di mesin yang sama, berbicara REST/HTTP. Tidak ada dependensi crate antar lapis.

```
UI (PITIPIWPIW app)
   │  REST
   ├──► Pintu Pipipiw  :42617  — REST inti (memori, loop, tool) [modul vendored]
   ├──► Kandang         :7420  — kontrol: misi, jadwal, policy, audit (Buku Harian)
   └──► Pipa            :3000  — relay A2A/MCP + antrian approval (Izin Dulu)
```

| Lapis | Port | Tanggung jawab | Pemilik keputusan |
|-------|------|----------------|-------------------|
| Pintu Pipipiw | 42617 | API internal inti: health, memory, agent loop | ADR 0001 (modul vendored, tak diubah) |
| Kandang | 7420 | Kontrol misi/policy/audit; aturan main first-match-wins; tidak ada aturan = tolak | Config operator |
| Pipa | 3000 | Relay A2A/MCP ke luar; antrian approval human-in-loop | Config operator |

Prinsip: UI tidak pernah bicara langsung ke dunia luar. Semua trafik keluar lewat Pipa, semua keputusan lewat Aturan Main di Kandang, semua inti lewat Pintu. Tiga pintu, satu atap.

---

## 3. Kontrak UI ↔ Layanan

| Kontrak | Aturan |
|---------|--------|
| Header aktor | `PipaClient` WAJIB set `x-duct-actor: human:owner` pada setiap request. Caller HTTP tanpa header tercatat sebagai `human:local` di Buku Harian |
| Auth Kandang | Semua endpoint `/api/*` butuh `Authorization: Bearer $KANDANG_HUB_TOKEN` — KECUALI `/api/health` |
| Bind address | Semua server menolak origin non-loopback. Hanya `127.0.0.1` / `::1` yang dilayani |

### 3.1 Header aktor (audit)

Buku Harian mencatat siapa yang memicu aksi. Tanpa header eksplisit, semua aksi lokal menyatu jadi `human:local` — jejak audit jadi kabur. Maka header ini adalah kontrak, bukan konvensi:

```
x-duct-actor: human:owner
```

Uji: request tanpa header → tercatat `human:local`; request dengan header → tercatat persis nilainya. G5/G2 mencakup kedua kasus.

### 3.2 Bearer token

Kandang mengatur misi dan policy — permukaan yang paling sensitif. `KANDANG_HUB_TOKEN` diset via env, tidak pernah ditulis ke file (lanjutan aturan BYOK). `/api/health` bebas token karena hanya dipakai Cek Napas (polling tiap 5 detik) dan tidak membocorkan data.

### 3.3 Loopback only

Bind ke loopback, tolak origin lain. Eksporsi ke LAN/network adalah perubahan arsitektur — butuh ADR baru, bukan flag config.

---

## 4. Dinding Identitas (perpanjangan ADR 0001)

ADR 0001 memisahkan workspace UI dan runtime. ADR ini memperketat sisi identitas:

- UI (`app/`) tidak pernah depend crate internal — tidak ada `use` ke modul vendored, apa pun namanya.
- Integrasi murni REST: Pintu Pipipiw (inti), Kandang, Pipa. Tiga HTTP client, tiga set tipe yang di-mirror manual.
- Kode internal boleh tahu struktur inti; kode UI hanya tahu schema REST.

Analogi: dinding ADR 0001 memisahkan rumah dan tetangga; dinding ini memastikan tetangga tidak pernah tahu nama asli kita. 

---

## 5. Konsekuensi

| Area | Konsekuensi |
|------|-------------|
| `mcp_server.rs` (skeleton D7) | Tetap ada, sebagai endpoint internal di Pintu Pipipiw — bukan produk user-facing; tidak diberi nama eksternal di UI/docs |
| Overlay | Berubah dari jendela generik menjadi fitur **Izin Dulu** popup: antrian approval dari Pipa tampil di Mode Tempel, tombol `Boleh` / `Jangan` |
| Klien UI | Tiga client (inti, Kandang, Pipa); `PipaClient` menyetel `x-duct-actor` |
| Testing | G2 menambah kasus: header aktor ada/tidak ada; Bearer ada/tidak ada; origin non-loopback ditolak |
| Docs | Semua nama eksternal hapus; file path internal hanya di runbook developer dengan catatan "nama internal vendored" |

## Alternatif yang Ditolak

- **UI depend crate internal** — menabrak dinding ADR 0001; coupling compile-time + identitas bocor.
- **Audit via session/cookie** — lebih rumit dari satu header; header eksplisit mudah dites dan mudah diaudit di log.
- **Kandang tanpa auth** — kontrol policy tanpa auth = siapa pun di mesin bisa ubah Aturan Main. Ditolak.

## Referensi

- [persona.md](../persona.md) — tabel pemetaan, aturan nama
- [ADR 0001](./0001-pemisahan-jendela-inti.md) — pemisahan jendela dan inti
- [specs.md](../specs.md) — kontrak REST detail
- [architecture.md](../architecture.md) — diagram tiga lapis
