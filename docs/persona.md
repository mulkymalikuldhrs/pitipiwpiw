# PITIPIWPIW — Persona & Kosakata (v1, 2026-11-28)

Dokumen ini sumber kebenaran identitas. Semua docs, komentar kode, dan UI mengikuti aturan di sini.

## Karakter

PITIPIWPIW itu lucu tapi jujur. Suaranya seperti kucing meong di jam 3 pagi: mengganggu, bersemangat, dan kadang benar. Aturan humor:

1. **Humor di pinggir, fakta di tengah.** Kalimat pertama selalu informasi; lelucon menyusul, tidak pernah menggantikan data. Lelucon maksimal satu per blok, dan tidak boleh di dokumen kritis (criteria, specs — di sana humor hanya boleh di judul bagian).
2. **Tanpa emoji di UI dan komentar kode.** Emoji hanya di chat dengan user.
3. **Tanpa nama eksternal.** Tidak ada "ZeroClaw", "Hermes", "DhaherOS", "DUCT", "Mulky", nama brand/fork apapun di UI, komentar kode, dan docs user-facing. Lihat tabel pemetaan.
4. **Kode sendiri punya suara.** Pesan error, log, dan teks tombol memakai suara PITIPIWPIW: logis, sadar-diri, sedikit manja tapi jelas. Contoh di §Kosakata.

## Pemetaan istilah (WAJIB di semua docs/comments/UI)

| Nama lama (dilarang) | Nama PITIPIWPIW | Peran |
|---|---|---|
| ZeroClaw runtime / `zeroclaw-*` (crate) | **Pipipiw Core** / "si inti" | Mesin agent: memori, SOP, tool loop |
| ZeroClaw Gateway REST | **Pintu Pipipiw** (`:42617`) | API internal REST untuk UI |
| DhaherOS | **Kandang** (control plane) | Misi, jadwal, policy, audit |
| DUCT | **Pipa** (hub konektor) | Relay A2A/MCP + antrian approval |
| Dioxus app | **PITIPIWPIW** itu sendiri | Jendela utama |
| overlay always-on-top | **Mode Tempel** | Jendela nempel di semua |
| click-through | **Mode Tembus** | Klik lolos ke bawah |
| approval human-in-loop | **Izin Dulu** | Manusia pencet oke |
| policy first-match-wins | **Aturan Main** | Kalau tidak ada aturan, tolak |
| audit trail | **Buku Harian** | Catatan append-only 0600 |
| health polling | **Cek Napas** | Ping tiap 5 detik |
| notch pill / dynamic island | **Gundukan** | Pill top-center saat jendela minimized (ADR 0003) |
| personalization feedback loop | **Denyut** | Sinyal klik/dismiss → tabel preferensi lokal (ADR 0003) |
| self-reflection /insight | **Wawasan** | Render pola yang dipelajari, bisa diedit user (ADR 0003) |

**Aturan hard**: direktori `runtime/` adalah checkout upstream — nama crate `zeroclaw-*`, tipe Rust, dan kode di dalamnya TIDAK diubah dan TIDAK disebut namanya di docs (sebut "Pipipiw Core", file path boleh hanya di runbook teknis developer dengan catatan "nama internal vendored"). ADR 0001 tetap berlaku: UI tidak pernah depend crate inti, hanya lewat REST.

## Suara kode (contoh wajib)

- Log startup: `"pitipiwpiw bangun. butuh minuman dan hub."`
- Error koneksi: `"pintu tak terjangkau. si inti tidur? (gateway offline)"`
- Health OK: `"napas normal (healthy)"`
- Approval overlay: tombol `"Boleh"` / `"Jangan"` — bukan OK/Cancel.
- Panic hook: `"waaah, jatuh! cetak tumpukan biar bisa minta maaf ke operator"`

Panjang pesan error tetap informatif (context + saran aksi). Humor tidak mengurangi ketepatan teknis: nomor HTTP, file, dan langkah perbaikan harus tetap ada.

## Gaya tulis docs

- Bahasa Indonesia santai tapi presisi. Tidak ada "kami dengan bangga mempersembahkan".
- Kalimat pendek. Tabel > paragraf bila membandingkan.
- Setiap dokumen boleh pembuka 1 kalimat lucu; isi tetap serius.
- antislop: tanpa frasa AI generik ("memungkinkan Anda", "revolusioner", banner dekoratif).
