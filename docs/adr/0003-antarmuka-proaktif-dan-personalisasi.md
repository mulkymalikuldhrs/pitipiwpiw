# ADR 0003 — Antarmuka Proaktif (Gundukan) & Personalisasi On-Device

Tanggal: 2026-11-28
Status: Diterima
Memperpanjang: [ADR 0001](./0001-pemisahan-jendela-inti.md), [ADR 0002](./0002-pitipiwpiw-identity-integration.md)

---

## 1. Konteks

Saat jendela utama PITIPIWPIW di-minimize, agent dan ekosistemnya jadi tak terjangkau. Kita ingin cara agar agent tetap hadir — lewat "gundukan" (notch/dynamic island style pill) di tepi atas layar — plus personalisasi yang belajar dari user (eval/self-learn/smart alarm), semuanya on-device tanpa cloud.

Riset lapangan (2026-11-28) menunjukkan pola ini sudah matang di ekosistem Windows:

| Projek | Stack | Strategi jendela | Sumber |
|---|---|---|---|
| Dynamic Island for Windows (aixiasang) | Tauri 2 + React + Rust | Window top-edge, `always_on_top`, `skip_taskbar`, `set_ignore_cursor_events`, `SetWindowPos`/`SetWindowRgn` Win32 | [repo](https://github.com/aixiasang/Dynamic-Island-for-Windows), `src-tauri/src/window.rs` |
| Pillar Dynamic Island | Tauri + React + Rust | Sama: pill always-on-top, config `visible`, `decorations: false`, `transparent`, `skipTaskbar` di tauri.conf.json | [repo](https://github.com/warpirate/pillar-dynamic-island-for-windows) |
| Island for Windows (heyyczer) | Tauri | `make_overlay()`: `WS_EX_NOACTIVATE`+`WS_EX_TOPMOST`+`WS_EX_TOOLWINDOW` via SetWindowPos, strip atas tercadang, tidak mencuri focus | [repo](https://github.com/heyyczer/windows-dynamic-island), `window.rs` |
| Code Island | Windows-only, khusus coding island | Notch untuk status agent (Claude Code/Cursor), permission requests | [site](https://iroha-p.github.io/Code-Island) |
| AgentIsland | .NET/WPF | `Topmost="True"`, `ShowInTaskbar="False"`, `AllowsTransparency`, reposition saat WorkArea berubah | [repo](https://github.com/chicrafts/AgentIsland), `netfx/MainWindow.cs` |
| Alice Desktop | — | Island 372px hidden di tepi atas, muncul saat dibutuhkan, memberi "tubuh" ke assistant (to-dos, chat, lists) | [avsolem](https://www.avsolem.com/work/alice-desktop) |
| Windows AppBar API | Win32 | `SHAppBarMessage`/`APPBARDATA`: daftarkan strip layar agar app lain tidak menimpa (cara taskbar bekerja) | [Microsoft Learn](https://learn.microsoft.com/en-us/windows/win32/api/shellapi/ns-shellapi-appbardata) |

## 2. Keputusan A — Gundukan (Notch Pill)

> **Catatan implementasi E1 (2026-11-30)**: E1 terkomit memakai **jendela utama yang di-morph** jadi pill via `Gundukan::attach(&Window, Sender<()>)` (overlay.rs) — ini **penyimpangan sementara** dari keputusan di bawah (island = jendela overlay terpisah). Alasan: satu event loop Dioxus desktop; membuat window kedua saat E1 butuh jalur `DesktopService::new_window` yang belum dijamah. Kontraknya: E2 **wajib** memulihkan keputusan asli ADR ini — undo morf E1 di jendela utama (region → style → size/decorations → posisi) dan pindahkan pill ke **window terpisah** via `DesktopService::new_window(dom, cfg)` (dioxus-desktop 0.7.10, desktop_context.rs:141), tetap dalam satu event loop. Kontrak rinci: specs.md §6.2 (E1) dan §6.2a (E2). Keputusan asli di bawah tidak berubah.

Tiga strategi kandidat, satu dipilih:

| Strategi | Cara | + | − | Keputusan |
|---|---|---|---|---|
| **Overlay topmost** (pola heyyczer/aixiasang) | Frameless window `always_on_top` + `skip_taskbar` + `WS_EX_NOACTIVATE`+`WS_EX_TOOLWINDOW`, diposisikan top-center via `SetWindowPos` | Tak perlu hook OS; Dioxus/WRY mendukung `always_on_top`, `skip_taskbar`, `decorations(false)`; tapi **Dioxus 0.7 tidak punya `set_ignore_cursor_events` native** — perlu Win32 FFI kecil | Bisa ketimpa fullscreen app | ✅ **Dipilih** — sesuai constraint Dioxus, cukup 1 modul Win32 FFI |
| **AppBar** (pola taskbar) | `SHAppBarMessage(ABM_NEW)` — daftarkan strip; OS reserve area | App lain (termasuk fullscreen) menghormati strip | Lebih invasif; rescale semua jendela; tricky untuk show/hide dinamis | ⏸ Tunda (Post-G8, optional "Mode Reservasi") |
| **Deskband / taskbar host** | Menyuntik UI ke taskbar | Native feel | Deskband deprecated sejak Win7; Windows 11 butuh lib pihak ketiga dan bisa pecah tiap update | ❌ Ditolak |

**Keputusan**: Mode Tempel (overlay.rs) di-refactor jadi **dua mode**:
- **Gundukan Mini** (default saat minimized): pill 320×48 top-center, `always_on_top` + `skip_taskbar` + no-activate (via FFI `WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW`). Menampilkan: status Cek Napas (hijau/kuning/merah), izin pending (Izin Dulu popup dari ADR 0002 §5), notifikasi.
- **Jendela utama**: klik pill → restore jendela utama. Pill hilang saat main window visible.

**Koreksi desain penting (dari deep-dive source code, bukan README)**: tidak ada satu pun proyek island yang memakai pattern "main window minimized, island tetap show" secara literal. Pola sebenarnya — **island adalah jendela overlay terpisah yang SELALU hidup**, dan jendela utama sembunyi terpisah dari island [FAKTA, source `window.rs` aixiasang/heyyczer, `MainWindow.cs` AgentIsland, Alice Desktop]. Tiga komponen wajib:

1. **Placement**: fixed top-center, y≈0 (PILLAR, aixiasang, AgentIsland, Alice) atau strip full-width draggable (heyyczer).
2. **Visibility control** — dua kandidat:
   - *Click-through hit-test polling* (thread 25-30ms, toggle `set_ignore_cursor_events` + emit hover event) — dipakai aixiasang & heyyczer.
   - *`SetWindowRgn` region morphing* — window fixed-size TIDAK pernah diresize; visibility 100% via region (hidden = strip 372×4px, expanded = full). Zero polling, idle CPU ~0, hover <30ms — dipakai Alice Desktop.
   - **Pilihan: SetWindowRgn ala Alice** — paling murah, tanpa polling thread, cocok budget <50MB RAM PRD. Hit-test thread jadi fallback kalau region morphing berdehit di WRY/Dioxus.
3. **Focus discipline**: `WS_EX_NOACTIVATE` + `WS_EX_TOOLWINDOW` + subclass `WM_WINDOWPOSCHANGING` (tambah `SWP_NOACTIVATE`) + re-assert `HWND_TOPMOST` di setiap foreground change (Windows bisa drop topmost bit — [FAKTA, heyyczer `window.rs:556` `overlay_proc`]). Grace activation 1000ms saat pill butuh keyboard (popup izin).

**Integrasi status agent** (untuk FR-12): HTTP hook endpoint localhost (pola aixiasang `:8787` / heyyczer `:5199`) → state machine `idle/working/waiting/done/error` dengan proteksi "Waiting tidak boleh tertimpa event telat". Untuk PITIPIWPIW cukup satu endpoint di Pintu Pipipiw (sudah ada REST `:42617`) — tidak perlu port baru.

**Escape hatch**: pill disembunyikan otomatis saat app fullscreen terdeteksi (`SHQueryUserNotificationState == QUNS_BUSY/QUNS_RUNNING_D3D_FULL_SCREEN`) — hindari ganggu gaming/presentasi.

## 3. Keputusan B — Personalisasi On-Device (Eval / Self-Learn / Smart Alarm)

Pola riset arxiv 2025-2026 (Coco/Deep Personalization, Lehigh 1000-persona, Memo, Qualcomm):

**Closed loop 3 tahap** [FAKTA, Coco paper — arxiv 2611.13457]:

```
┌─────────────────────────────────────────────────────────┐
│ 1. OBSERVATION — pengamat murah, selalu jalan           │
│    aktivitas → struktur + konteks jangka panjang        │
│                ↓                                        │
│ 2. DECISION — model kecil: tawarkan bantuan?            │
│    alarm sekarang? senyap?                              │
│    dikondisikan: konteks + model preferensi per-user    │
│                ↓                                        │
│ 3. FEEDBACK — setiap intervensi = label implisit        │
│    accept / reject / ignore / missed-opportunity        │
│    → update model preferensi                            │
└─────────────────────────────────────────────────────────┘
```

### 3.1 Alarm Tiga Lapis (Smart Alarm)

Pola umum [FAKTA, Memo docs + Coco]:
1. **Aturan eksplisit** — quiet hours yang di-set user selalu menang.
2. **Pola statistik** — "user biasanya aktif jam 09:00-11:00" (butuh evidence bertumpuk; kebiasaan yang dinyatakan user dipercaya langsung, kebiasaan yang diamati butuh statistical evidence).
3. **Gating model** — model kecil putuskan "tawarkan / senyap" dari konteks + preferensi.

**Sinyal feedback yang dipelajari** (setiap munculnya gundukan/banner):
- Klik (accept) → naikkan skor
- Dismiss (Not now) → turunkan skor, coba lagi nanti
- "Stop asking" → matikan fitur tsb secara permanen [FAKTA, Memo `Yes / Not now / Stop asking`]

### 3.2 Implementasi Kecil On-Device (tanpa training)

Bukan LoRA, bukan SFT — cukup:
- **Tabel preferensi** per kategori (jam aktif, jenis notifikasi yang diterima/ditolak, quiet hours).
- **Statistik sederhana** (frekuensi accept/dismiss per jam × jenis event) — update online, Bayesian / EMA.
- **Self-reflection berkala** (ala Memo `/insight`): setiap N hari, ringkas pola jadi aturan yang bisa dibaca/diedit user — transparan, bukan black-box [FAKTA, Memo; INFERENSI: pola ini cocok untuk PITIPIWPIW karena user teknis].
- **Prompt evolution** (bukan activation steering/LoRA): pola belajar jadi teks kontekstual yang di-inject ke preamble agent — paling murah, cukup untuk kasus kita [INFERENSI dari Coco-PE; alternatif Coco-LoRA dianggap overkill].

### 3.3 Non-Negotiable

- **On-device murni.** Observasi dianggap data sensitif — privasi adalah alasan desain, bukan sekadar optimasi [FAKTA, Coco + Qualcomm + Logyris semuanya setuju].
- **Correctable & legible**: user bisa lihat dan edit preferensi yang dipelajari. Assistant yang "kelihatan terlalu pintar menebak" bikin tidak nyaman [FAKTA, Lehigh 1000-persona user study].
- Tidak ada keputusan otonom berbahaya — semua tindakan tetap lewat Izin Dulu (ADR 0002 §5).

## 4. Fitur Tambahan (Cool Features yang Naik Prioritas)

| Fitur | Sumber inspirasi | Catatan |
|---|---|---|
| **Izin Dulu via Gundukan** | ADR 0002 §5 + Code Island | Popup izin muncul di pill, klik Boleh/Jangan langsung dari gundukan |
| **Suggestion banner 3 tombol** | Memo | Yes / Not now / Stop asking di gundukan — jadi sinyal feedback loop personalisasi |
| **Status agent live di pill** | Island for Windows (heyyczer), Code Island | "2 agent jalan, 1 nunggu izin, 0 error" |
| **Cek Napas mini-chart di pill** | — | sparkline health 1 jam terakhir |
| **Quiet hours otomatis deteksi fullscreen** | Windows API `SHQueryUserNotificationState` | Jangan ganggu saat user main game / presentasi |
| **/insight command** | Memo | "Kenapa aku ditawarin ini?" → jelaskan pola yang dipelajari + tombol edit |

## 5. Konsekuensi

### Positif
- Agent tetap terjangkau meski jendela utama minimized — visi "kucing garong selalu dekat".
- Personalisasi tanpa cloud, tanpa training berat — sesuai constraint on-device dan privasi.
- Dua ADR lama tetap berlaku: Dioxus-only, runtime/ tidak diubah, Izin Dulu tetap pintu semua tindakan.

### Negatif / Risiko
| Risiko | Mitigasi |
|---|---|
| Dioxus 0.7 tidak expose `set_ignore_cursor_events` / `WS_EX_NOACTIVATE` — perlu Win32 FFI manual | Modul `app/src/overlay.rs` tambah `#[cfg(windows)]` FFI kecil (SetWindowLongPtrW) — terisolasi, testable |
| `SetWindowRgn` morphing belum terbukti mulus di WRY/Dioxus (pola Alice Desktop = WPF native) | Fallback: hit-test click-through thread 25-30ms (pola aixiasang/heyyczer) — sudah diverifikasi jalan di Tauri, transferable ke WRY |
| Windows bisa drop topmost bit saat foreground change | Re-assert `HWND_TOPMOST` tiap perubahan foreground (pola heyyczer `ensure_topmost`) |
| Fullscreen app menimpa pill | `SHQueryUserNotificationState` gate sebelum show |
| Personalisasi jadi "creepy" | Prinsip legible: semua pola bisa dilihat/edit/di-reset user |
| Loop feedback bias (jarang dipakai → makin jarang ditawari) | Epsilon: 5% kesempatan tetap tawarkan meski skor rendah (eksplorasi) |

### Netral
- Nama fitur: **Gundukan** (pill), **Denyut** (feedback loop), **Wawasan** (/insight) — konsisten persona.md.

## 6. Fase Implementasi (masuk PRD §10)

| Fase | Deliverable | Prasyarat |
|---|---|---|
| **E1** | Gundukan Mini (overlay refactor: topmost + no-activate FFI + posisi top-center) | Mode Tempel (D3) jalan dulu |
| **E2** | Izin Dulu popup di gundukan (Boleh/Jangan) | E1 + Izin Dulu (ADR 0002 §5) |
| **E3** | Denyut v0 — feedback signals (klik/dismiss/stop) disimpan ke tabel preferensi lokal | E1 |
| **E4** | Smart alarm 3 lapis (aturan → statistik → gating) + quiet hours + fullscreen detect | E3 |
| **E5** | Wawasan (/insight): render pola yang dipelajari + tombol edit/reset | E3 |

## 7. Referensi

- [Dynamic Island for Windows (aixiasang)](https://github.com/aixiasang/Dynamic-Island-for-Windows) — Tauri 2 window strategy
- [Pillar Dynamic Island](https://github.com/warpirate/pillar-dynamic-island-for-windows) — Tauri conf overlay pattern
- [Island for Windows (heyyczer)](https://github.com/heyyczer/windows-dynamic-island) — `WS_EX_NOACTIVATE` overlay pattern (dipilih)
- [Code Island](https://iroha-p.github.io/Code-Island) — status agent di notch
- [AgentIsland (chicrafts)](https://github.com/chicrafts/AgentIsland) — WPF Topmost pattern, reposition saat WorkArea berubah
- [Alice Desktop (avsolem)](https://www.avsolem.com/work/alice-desktop) — island sebagai "tubuh" assistant
- [APPBARDATA / SHAppBarMessage](https://learn.microsoft.com/en-us/windows/win32/api/shellapi/ns-shellapi-appbardata) — AppBar API (opsi tunda)
- [ITaskbarList3::SetOverlayIcon](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-itaskbarlist3-setoverlayicon) — fallback status via taskbar overlay icon (murah, no extra window)
- [Coco — Deep Personalization (arXiv 2611.13457)](https://arxiv.org/html/2611.13457) — Observer/Decision/Feedback loop, self-reflective feedback, F1 0.199→0.515
- [Learning Preference-Aligned Proactive Assistants (arXiv 2602.04000)](https://arxiv.org/html/2602.04000) — 2-stage framework, legibility & correctability penting (user study 34 orang, 62% prefer personalized)
- [Memo — Proactive Learning](https://memocpp.com/docs/features/proactive) — Yes/Not now/Stop asking, /insight, minimal mode
- [Qualcomm Personal AI Agents](https://www.qualcomm.com/news/onq/2026/09/personal-ai-agents-day-in-life) — ambient intelligence layer
- [NVlabs/deep-personalization](https://github.com/NVlabs/deep-personalization) — code Coco
