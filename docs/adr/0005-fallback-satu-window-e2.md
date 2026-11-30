# ADR 0005 — Fallback Satu-Window untuk Popup Izin Dulu (E2)

Tanggal: 2026-12-01
Status: Diterima (dengan stop-loss tercatat)
Memperpanjang: [ADR 0003](./0003-antarmuka-proaktif-dan-personalisasi.md), [ADR 0004](./0004-ambil-implementasi-duct-dhaheros.md)

---

## 1. Konteks

Kontrak ADR 0003 (catatan implementasi E1) mewajibkan E2 memindahkan pill ke **window terpisah** via `DesktopService::new_window(dom, cfg)` (dioxus-desktop 0.7.10, desktop_context.rs:141) sehingga gundukan tetap hidup saat jendela utama disembunyikan — pola yang dipakai seluruh island shipped di riset lapangan ADR 0003 (Dynamic Island for Windows, Pillar, Island for Windows, AgentIsland: island = overlay jendela terpisah yang selalu hidup; **tidak satu pun** memakai pola "main window minimized, island tetap tampil").

Implementasi E2 berjalan tiga kali gagal mencapai jendela terpisah (tiga agent runtime mati: rabbit-hole penelusuran source registry + ENOSPC disk kritis), bukan karena API tidak ada — `new_window` terverifikasi ada di desktop_context.rs:141, dengan catatan webview2 async (dioxus-desktop 0.7.10). Untuk membuka blokir pengiriman E2, diambil fallback **satu-window** (2026-11-30, komit `04c14a1`):

- Popup Izin Dulu = morph pill 320×48 ↔ 320×168 di jendela utama yang sama (`set_pill_morph`), `ApprovalPopup` komponen rsx biasa (design.md §5.7).
- E2a/c/d/e/f/g terpenuhi penuh sesuai specs.md §6.2a (gates 6/6 hijau: check, clippy -D warnings, test 5/5, fmt, run 15s no-panic).

## 2. Keputusan

1. **E2 dikirim dengan fallback satu-window.** Popup approval hidup di jendela utama; E2b (jendela pill terpisah) **DITUNDA, bukan dihapus**.
2. **Konsekuensi diterima (direkam, bukan disembunyikan):**
   - Popup terikat cycle hidup jendela utama: main panik/tutup → popup ikut mati.
   - Main window disembunyikan penuh → pill + popup hilang. Untuk asisten proaktif, ini berarti Izin Dulu gagal tepat saat user bekerja di tempat lain — deviasi nyata dari premis island always-visible.
3. **Stop-loss spike E2b (syarat pengangkatan tunda):** satu sesi spike terbatas — bila `DesktopService::new_window` bertentangan dengan single event loop, jalur cadangan = jendela overlay Win32 polos (`CreateWindowEx` + `WS_EX_NOACTIVATE|TOOLWINDOW|TOPMOST`, seperti pola riset ADR 0003), tanpa VirtualDom kedua. Spike kedua gagal = kembali tunda; jangan percobaan tanpa batas.
4. **Permanenisasi** fallback ini hanya sah lewat ADR baru dengan bukti kegagalan spike — bukan lewat diam-diam menghapus E2b dari todo.md.

## 3. Konsekuensi

- todo.md: E2a/c/d/e/f/g dicoret; E2b tetap terbuka dengan label DITUNDA + rujukan ADR ini.
- specs.md §6.2a E2b tetap dokumen target, bukan keputusan batal.
- Laporan council 2026-12-01 (4 suara: Architect/Skeptic/Pragmatist/Critic) = dasar poin 2-3; konsensus: tidak ada suara yang mendukung permanenisasi tanpa spike.
