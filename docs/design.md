# PITIPIWPIW — DESIGN SYSTEM (Antislop-UI)

Satu aksen, nol gradient, nol emoji. Kucing garong tetap harus bisa dibaca.

Tanggal: 2026-11-28  
Versi: 1.1  
Style: antislop-ui — tanpa gradient default, 1 aksen, tanpa emoji di UI, motion = feedback saja

---

## 1. Prinsip Desain

1. **No gradient default** — flat colors saja. Gradient hanya jika user minta eksplisit.
2. **Satu warna aksen** — semua highlight pakai `--accent`. Jangan multi-warna.
3. **No emoji di UI** — icon pakai SVG inline, bukan emoji.
4. **Motion = feedback saja** — animasi hanya untuk state change (loading, success, error). No decorative animation.
5. **Kontras dulu** — WCAG 2.2 AA minimum (4.5:1 normal text, 3:1 large).
6. **Data-dense, chrome-lean** — priority konten; border dan spacing fungsional.
7. **Dinding Identitas** — UI tidak pernah menyebut nama internal vendored (lihat architecture.md §0). Semua label memakai kosakata PITIPIWPIW.

---

## 2. Design Tokens (theme.rs contract)

```rust
pub struct Theme {
    pub bg: &'static str,       // background utama
    pub fg: &'static str,       // teks utama
    pub muted: &'static str,    // teks sekunder
    pub surface: &'static str,  // card/panel background
    pub border: &'static str,   // border/garis
    pub accent: &'static str,   // WARNA AKSEN TUNGGAL
    pub success: &'static str,  // status ok
    pub warning: &'static str,  // status degraded
    pub error: &'static str,    // status error
}

pub const DARK_WARM_MONO: Theme = Theme {
    bg: "#101014",
    fg: "#e8e8ec",
    muted: "#9a9aa4",
    surface: "#17171d",
    border: "#2a2a33",
    accent: "#d97706",      // amber — warm, satu aksen
    success: "#22c55e",
    warning: "#eab308",
    error: "#ef4444",
};
```

**Aturan penggunaan warna**:
- `--accent` HANYA untuk: active tab, primary button, focus ring, link. Bukan dekorasi.
- `--success/--warning/--error` hanya untuk status indikator (dot **Cek Napas**, level log). Bukan tombol.
- Warna lain dilarang. Tidak ada biru default, tidak ada ungu gradient.

---

## 3. Tipografi

| Level | Font | Size | Weight | Line-height |
|-------|------|------|--------|-------------|
| Display (h1) | system-ui | 24px | 600 | 1.2 |
| Title (h2) | system-ui | 18px | 600 | 1.3 |
| Body | system-ui | 14px | 400 | 1.5 |
| Small/caption | system-ui | 12px | 400 | 1.4 |
| Mono (code, log) | ui-monospace, Consolas | 13px | 400 | 1.5 |

- Font stack: `system-ui, -apple-system, "Segoe UI", sans-serif` — zero web font download.
- Tidak ada heading lebih dari 2 level di satu layar.

---

## 4. Spacing & Layout

- Spacing scale: 4 / 8 / 12 / 16 / 24 / 32 (px) — langkah konsisten, jangan arbitrary.
- Layout: single column di 480×640 default window; 2 kolom jika di-resize > 720px.
- Card padding: 12px; section gap: 16px; page padding: 24px.

### Kontrak ukuran window (sumber: `app/src/overlay.rs`)

| Mode | Ukuran logis | Sumber |
|------|--------------|--------|
| Pill idle / hover penuh | 320×48 | `PILL_W`/`PILL_H` |
| Pill disembunyikan (Clock) | 320×6 (`PEEK_H`) | `region_geometri(Peek)` |
| Pill disembunyikan (StripInvis) | 320×2 (`STRIP_INVIS_H`) | `region_geometri(Invis)` |
| Pill dengan popup approval | 320×168 (`POPUP_H`) | `region_geometri(mode, true)` |
| Window lepas pill | 815×77 | `detach()` |
| Window studio default | 480×640 | `buka_studio()` |

Catatan: 815×77 adalah window "lepas dari pill" (dekorasi + resizable), bukan
canvas komponen; 420×320 tetap ukuran isi studio. Region clip selalu
`PILL_W` agar hover tidak hilang saat tinggi berubah.

---

## 5. Komponen Inti

### 5.1 Status Indicator (**Cek Napas**)
```
● healthy   → --success dot + label "napas normal (healthy)"
● degraded  → --warning dot + label
● unhealthy → --error dot + label "pintu tak terjangkau. si inti tidur?"
```
Dot = 8px circle, label 12px muted. Bukan progress bar dekoratif. Polling tiap 5 detik, request timeout 2s.

### 5.2 Button
```
Primary:  bg --accent, fg #101014 (dark text on amber), radius 6px, padding 8px 16px
Secondary: bg transparent, border 1px --border, fg --fg
Danger:   bg --error, fg white — hanya untuk destructive (delete, stop)
Disabled: opacity 0.4, cursor not-allowed
```
No shadow, no gradient, no transform hover. Hover = brightness 1.1 saja.

Tombol approval **Izin Dulu**: label `"Boleh"` / `"Jangan"` — bukan OK/Cancel (kontrak persona.md).

### 5.3 Input
```
bg --surface, border 1px --border, radius 6px, padding 8px
Focus: border --accent (2px), NO glow/shadow
Error: border --error + text --error 12px di bawah
```

### 5.4 Table (agent list, tool history)
```
Header: fg --muted, 12px, uppercase, letter-spacing 0.5px
Row: border-bottom 1px --border; hover bg --surface
Density: padding 8px 12px
```

### 5.5 Tabs
```
Active: fg --fg, border-bottom 2px --accent
Inactive: fg --muted
Container: border-bottom 1px --border
```

### 5.6 Log/Console Panel
```
bg #0a0a0d (lebih gelap dari bg), mono 12px
Timestamp: --muted; level INFO: --fg; WARN: --warning; ERROR: --error
No line-number decoration; copy button muncul saat hover
```

Log startup wajib suara PITIPIWPIW: `"pitipiwpiw bangun. butuh minuman dan hub."`

### 5.7 ApprovalPopup (Izin Dulu, fase E2)

Popup approval muncul **di bawah pill Gundukan**: pill tetap 320×48 top-center, popup 320×~120 persis di bawahnya (top-center, y = 48px). Kontrak visual specs.md §6.2a.

**Prop**:

```rust
pub struct Approval {
    pub id: String,
    pub target: String,
    pub action: String,
    pub hash: String,        // 8 char pertama params_hash — bukan "izinkan semuanya"
    pub expires_at: String,  // ISO 8601, ditampilkan ringkas
}
```

**Layout** (popup 320×~120, bg `--surface`, border 1px `--border`, radius 8px):

```
┌────────────────────────────────────┐
│  IZIN DULU                    12px │  ← label --muted, uppercase
│  {target}                     14px │  ← fg, font-weight 600, ellipsis 1 baris
│  aksi: {action}               12px │  ← fg
│  hash: {hash} · tempo: {expires}  │  ← mono 12px --muted
│                                    │
│  [ Boleh ]         [ Jangan ]      │  ← Boleh: primary; Jangan: secondary
└────────────────────────────────────┘
```

- Tombol **Boleh** = gaya primary (bg `--accent`, fg `--bg`); tombol **Jangan** = secondary (border `--border`). Bukan OK/Cancel (design.md §5.2).
- Baris status/loading/error menggantikan isi saat state berubah, tinggi popup boleh melar 8-16px (bukan reflow penuh).

**State**:

| State | Tampilan |
|-------|----------|
| `idle` (pending) | layout penuh di atas |
| `loading` | tombol disabled (opacity 0.4), teks status 12px --muted: *"mengirim keputusan…"* |
| `success` | popup menutup sendiri; pill kembali ke state sebelumnya |
| `error` | teks 12px `--error` + border flash `--error` 200ms sekali (design.md §6); bila status sudah final di server (409) popup menutup 2 dtk kemudian, bila gagal sementara (jaringan/5xx) popup kembali dan tombol aktif lagi |

**Pesan 409 (persona, bukan error mentah)** — mapping dari `DecisionError` (specs.md §6.2a):

| DecisionError | Pesan popup |
|---------------|-------------|
| `SudahDiputuskan` | *"izin ini sudah diputuskan"* |
| `TempoHabis` | *"tempohnya habis"* |
| `Lain(detail)` | *"izin ini tidak bisa diputuskan: {detail}"* |

Pesan error state pakai `--error`, ditampilkan di dalam popup (bukan dialog terpisah), tetap menyertakan detail. Setelah 409, popup menutup otomatis 2 detik kemudian; daftar approval di-refresh dari polling.

Humor maksimal satu per pesan error, dan hanya untuk error generik — 409 tetap lugas.

---

### 5.8 Mode Tembus (click-through sementara)

Tombol `Mode Tembus` memasang `WS_EX_TRANSPARENT` sehingga klik lolos ke
jendela di bawahnya. Karena jendela tidak lagi menerima klik, tombolnya tidak
bisa dimatikan manual: aktif selama 10 detik (`TEMBUS_DETIK`) lalu kembali
normal otomatis. Label saat aktif `Tembus aktif · 10 dtk`, tombol disabled.

## 6. Motion (Feedback Saja)

| Trigger | Animasi | Duration |
|---------|---------|----------|
| Loading state | Skeleton shimmer ATAU spinner, pilih satu | loop |
| Data update | Opacity fade 0→1 | 150ms |
| Error | Border flash --error | 200ms, sekali |
| Tab switch | None | 0 |
| Window show | None | 0 |

- Hormati `prefers-reduced-motion: reduce` → semua animasi jadi instant.
- Tidak ada: bounce, elastic, parallax, floating, typewriter.

---

## 7. Icon Guidelines

- SVG inline 16×16, stroke 1.5px, `stroke="currentColor"` — mewarisi warna teks.
- Sumber: tabler-icons atau lucide (MIT) — copy path, jangan load runtime.
- Icon hanya saat memperjelas fungsi; tidak per icon-per-item dekoratif.

---

## 8. Accessibility (WCAG 2.2 AA)

- Semua interactive element: focus ring terlihat (2px --accent, offset 2px).
- Keyboard: Tab order logis; Enter = invoke; Esc = close dialog.
- Kontras: cek semua kombinasi token — `--muted` di `--bg` harus ≥ 4.5:1.
- Screen reader: aria-label pada icon-only buttons; role="status" pada **Cek Napas** indicator.
- Touch/click target: minimal 32×32px.

---

## 9. Do NOT List (Antislop Enforcement)

- Emoji sebagai icon atau bullet
- Gradient (linear/radial/conic) di background, button, text
- Neon glow, box-shadow berwarna
- Animasi dekoratif (partikel, floating shapes)
- Border-radius > 12px (pill kecuali badge)
- Lebih dari 1 aksen color
- Font selain system stack
- Skeleton loading > 300ms sebelum tampilkan real data
- "Delete" tanpa confirm dialog
- Scroll horizontal di window 420px
- Nama internal vendored di string UI mana pun (Dinding Identitas)

---

## 10. Contoh RSX (Pattern Reference)

```rust
rsx! {
    div {
        style: "background:{t.bg};color:{t.fg};font:14px system-ui;padding:24px;height:100vh;",
        h1 { style: "font-size:24px;font-weight:600;margin:0 0 16px;", "PITIPIWPIW" }
        div {
            style: "display:flex;align-items:center;gap:8px;",
            span {
                style: "width:8px;height:8px;border-radius:50%;background:{t.success};",
                "aria-label": "Cek Napas: pintu sehat"
            }
            span { style: "color:{t.muted};font-size:12px;", "napas normal (healthy)" }
        }
        button {
            style: "background:{t.accent};color:{t.bg};border:none;border-radius:6px;padding:8px 16px;font-weight:600;cursor:pointer;",
            onclick: move |_| {},
            "Invoke Tool"
        }
    }
}
```

---

*Design tokens adalah kontrak visual. Perubahan warna aksen butuh update theme.rs + docs sinkron.*
