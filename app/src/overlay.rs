//! Mode Tempel & Mode Tembus + Gundukan Mini (ADR 0003 fase E1).
//! Kontrak: docs/specs.md. Desain pill: docs/adr/0003-gundukan-denyut-wawasan.md.
//!
//! Mode Tempel = always-on-top; Mode Tembus = klik lolos ke jendela di bawah.
//! Gundukan = pill 320x48 top-center. E1: JENDELA UTAMA morph jadi pill
//! (ukuran + tanpa decoration diterapkan saat attach). Window pill TERPISAH
//! (multi-window) menyusul di E2 saat popup Izin Dulu butuh jendela kedua.
//!
//! Klik dideteksi thread hit-test polling: WS_EX_NOACTIVATE menelan
//! WM_LBUTTONDOWN dari klik normal saat window tidak aktif, jadi kita intip
//! GetAsyncKeyState manual (pola Alice, ADR 0003 §2), bukan subclass wndproc.
#![cfg_attr(windows, allow(dead_code))] // set_clickthrough & set_pill_visible terpakai fase berikutnya.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;

/// Dimensi pill (logis; dikonversi fisik pakai scale monitor).
const PILL_W: i32 = 320;
const PILL_H: i32 = 48;
/// Tinggi strip saat pill "tersembunyi" — cuma menyembul 6px.
const PEEK_H: i32 = 6;
/// E-vis (kontrak specs.md §6.2b): tinggi strip tak terlihat — region 2px
/// dengan alpha 0. Strip ini TIDAK memengaruhi hit-test: rect window tetap
/// PILL_W×PILL_H, hover di area itu tetap terdeteksi.
const STRIP_INVIS_H: i32 = 2;

/// Mode studio: jendela dilepas dari region pill supaya dashboard bisa
/// dipakai (klik Gundukan). Thread pill (hit-test/hover/detak/sync) diam.
static STUDIO: AtomicBool = AtomicBool::new(false);

pub fn studio_aktif() -> bool {
    STUDIO.load(Ordering::Relaxed)
}

/// Mode tampilan idle pill (E-vis, pola Oyenza "hidden until hover").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum IdleMode {
    /// Default: pill penuh; tersembunyi = menyembul strip 6px (pola Alice E1).
    #[default]
    Clock,
    /// Hidden until hover: tersembunyi = strip 2px tak terlihat; muncul
    /// penuh saat kursor masuk area pill, hilang lagi saat keluar.
    StripInvis,
}

/// Status Gundukan: hwnd pill + mode visible (dibaca thread hit-test).
pub struct GundukanState {
    hwnd: isize,
    visible: AtomicBool,
    /// E-vis: mode idle (Clock default, StripInvis = hidden until hover).
    /// Ditulis dari UI thread sekali saat attach; dibaca thread hit-test.
    idle_mode: AtomicIdleMode,
}

/// AtomicIdleMode: wrapper AtomicU8 untuk IdleMode (thread-safe lintas
/// hit-test thread dan UI thread tanpa Mutex).
#[derive(Default)]
struct AtomicIdleMode(std::sync::atomic::AtomicU8);

impl AtomicIdleMode {
    fn load(&self) -> IdleMode {
        match self.0.load(Ordering::Relaxed) {
            1 => IdleMode::StripInvis,
            _ => IdleMode::Clock,
        }
    }
    #[allow(dead_code)] // setter dipakai fase konfigurasi user (E-vis lanjutan).
    fn store(&self, m: IdleMode) {
        let v = match m {
            IdleMode::Clock => 0,
            IdleMode::StripInvis => 1,
        };
        self.0.store(v, Ordering::Relaxed);
    }
}

impl GundukanState {
    #[cfg(windows)]
    fn new(hwnd: isize) -> Self {
        Self {
            hwnd,
            visible: AtomicBool::new(true),
            idle_mode: AtomicIdleMode::default(),
        }
    }

    pub fn hwnd(&self) -> isize {
        self.hwnd
    }

    pub fn is_visible(&self) -> bool {
        self.visible.load(Ordering::Relaxed)
    }

    /// E-vis: baca mode idle (pemanggil: thread hover-detek).
    fn idle(&self) -> IdleMode {
        self.idle_mode.load()
    }

    /// E-vis: getter publik mode idle untuk caller tanpa state internal
    /// (sync loop main.rs hanya pegang Arc<GundukanState>).
    pub fn idle_mode(&self) -> IdleMode {
        self.idle_mode.load()
    }

    /// E-vis: pilih mode idle dari UI/konfigurasi (loop kontrak→implementasi
    /// tertutup: attach → set_idle_mode(StripInvis) → hover thread aktif).
    pub fn set_idle_mode(&self, mode: IdleMode) {
        self.idle_mode.store(mode);
        // Region instan mengikuti mode: Clock sembunyi = Peek 6px,
        // StripInvis sembunyi = Invis 2px. Visible state tidak berubah.
        if !self.is_visible() {
            let region = match mode {
                IdleMode::Clock => RegionMode::Peek,
                IdleMode::StripInvis => RegionMode::Invis,
            };
            unsafe {
                set_pill_region3(self.hwnd, region);
            }
        }
    }

    /// Tampilkan atau sembunyikan pill. Mode Clock: sembunyi = menyembul
    /// 6px (pola Alice E1). Mode StripInvis (E-vis): sembunyi = strip 2px
    /// tak terlihat — hover thread pegang kebangkitan penuh, sini pegang
    /// kepergiannya, jadi Cek Napas/fullscreen tidak menimpa Invis dengan Peek.
    #[cfg(windows)]
    pub fn set_visible(&self, visible: bool) {
        if studio_aktif() {
            return;
        }
        self.visible.store(visible, Ordering::Relaxed);
        let mode = if visible {
            RegionMode::Full
        } else if self.idle() == IdleMode::StripInvis {
            RegionMode::Invis
        } else {
            RegionMode::Peek
        };
        unsafe {
            set_pill_region3(self.hwnd, mode);
        }
    }
    #[cfg(not(windows))]
    pub fn set_visible(&self, _visible: bool) {}
}

/// Mode region 3-negasi (E-vis kontrak specs.md §6.2b): full pill / strip
/// 6px menyembul / strip 2px tak terlihat (alpha 0 via region tipis saja).
#[cfg(windows)]
enum RegionMode {
    Full,
    Peek,
    /// Strip 2px di tepi atas: nyaris tak kasatmata (region cuma 2px,
    /// sisanya clip). Rect window tetap PILL_W×PILL_H — hover tetap kena.
    Invis,
}

#[cfg(windows)]
impl RegionMode {
    fn dimensi(self) -> (i32, i32) {
        match self {
            Self::Full => (PILL_H, 24),
            Self::Peek => (PEEK_H, 6),
            Self::Invis => (STRIP_INVIS_H, 2),
        }
    }
}

/// Satu-satunya pemilik pemetaan tinggi/radius region (Quality audit: tiga
/// jalur CreateRoundRectRgn terpisah rawan menyimpang).
#[cfg(windows)]
fn region_geometri(mode: RegionMode, popup_buka: bool) -> (i32, i32) {
    const POPUP_H: i32 = 168;
    if popup_buka {
        (POPUP_H, 24)
    } else {
        mode.dimensi()
    }
}

/// Region terakhir yang sudah dipasang per HWND. Poll 500ms memanggil
/// `set_visible` terus-menerus; tanpa cache ini `SetWindowRgn` + alokasi
/// region jalan 2x/detik walau tinggi tidak berubah (AuditPerformance).
#[cfg(windows)]
static REGION_HWND: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);
#[cfg(windows)]
static REGION_H: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);

#[cfg(windows)]
unsafe fn terapkan_region(hwnd: isize, h: i32, radius: i32) {
    use std::sync::atomic::Ordering;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::Graphics::Gdi::{CreateRoundRectRgn, SetWindowRgn};

    if REGION_HWND.load(Ordering::Relaxed) == hwnd && REGION_H.load(Ordering::Relaxed) == h {
        return;
    }
    let hrgn = unsafe {
        // SetWindowRgn memakai piksel fisik; PILL_W/h logis. Tanpa skala DPI,
        // region 320 px memotong jendela 480 px di layar 150% dan separuh
        // kanan pill (tombol Buka Studio) jadi tak bisa diklik.
        use windows::Win32::UI::HiDpi::GetDpiForWindow;
        let dpi = GetDpiForWindow(HWND(hwnd as *mut _));
        let skala = if dpi == 0 { 1.0 } else { f64::from(dpi) / 96.0 };
        let w = (f64::from(PILL_W) * skala).round() as i32;
        let hf = (f64::from(h) * skala).round() as i32;
        let r = (f64::from(radius) * skala).round() as i32;
        CreateRoundRectRgn(0, 0, w, hf, r, r)
    };
    unsafe {
        SetWindowRgn(HWND(hwnd as *mut _), hrgn, windows::Win32::Foundation::TRUE);
    }
    REGION_HWND.store(hwnd, Ordering::Relaxed);
    REGION_H.store(h, Ordering::Relaxed);
    // Region sengaja tidak di-free: begitu SetWindowRgn sukses, Windows yang
    // memilikinya (lifetime = window). Free manual = double-free.
}

#[cfg(windows)]
unsafe fn set_pill_region3(hwnd: isize, mode: RegionMode) {
    let (h, radius) = region_geometri(mode, false);
    unsafe { terapkan_region(hwnd, h, radius) }
}

/// Ekstile pill: tidak mau fokus, tidak di taskbar, selalu paling depan.
/// WS_EX_TOOLWINDOW sekalian membuat window tidak muncul di taskbar.
#[cfg(windows)]
pub fn set_gundukan_style(hwnd: isize) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        GWL_EXSTYLE, GetWindowLongPtrW, SetWindowLongPtrW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
        WS_EX_TOPMOST,
    };
    let hwnd = HWND(hwnd as *mut _);
    unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        SetWindowLongPtrW(
            hwnd,
            GWL_EXSTYLE,
            style
                | (WS_EX_NOACTIVATE.0 as isize)
                | (WS_EX_TOOLWINDOW.0 as isize)
                | (WS_EX_TOPMOST.0 as isize),
        );
    }
}

#[cfg(not(windows))]
pub fn set_gundukan_style(_hwnd: isize) {}

/// Re-assert topmost: app fullscreen lain suka mencuri Z-order.
/// Panggil berkala (tiap 2 detik) dari thread detak Gundukan.
#[cfg(windows)]
pub fn assert_topmost(hwnd: isize) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        HWND_TOPMOST, SET_WINDOW_POS_FLAGS, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SetWindowPos,
    };
    let hwnd = HWND(hwnd as *mut _);
    unsafe {
        let _ = SetWindowPos(
            hwnd,
            HWND_TOPMOST,
            0,
            0,
            0,
            0,
            SET_WINDOW_POS_FLAGS(SWP_NOMOVE.0 | SWP_NOSIZE.0 | SWP_NOACTIVATE.0),
        );
    }
}

#[cfg(not(windows))]
pub fn assert_topmost(_hwnd: isize) {}

/// Terlihat via SetWindowRgn (E-vis mode-aware): caller tanpa state (hanya
/// hwnd, mis. sync loop) dapat menyatakan mode idlenya sendiri. Default
/// Clock = perilaku E1 (strip 6px); StripInvis = strip 2px tak terlihat.
#[cfg(windows)]
pub fn set_pill_visible(hwnd: isize, visible: bool, mode: IdleMode) {
    let region = match (visible, mode) {
        (true, _) => RegionMode::Full,
        (false, IdleMode::StripInvis) => RegionMode::Invis,
        (false, IdleMode::Clock) => RegionMode::Peek,
    };
    unsafe {
        set_pill_region3(hwnd, region);
    }
}

#[cfg(not(windows))]
pub fn set_pill_visible(_hwnd: isize, _visible: bool, _mode: IdleMode) {}

/// Morph popup (kontrak E2 langkah 6): region pill 320×48 → 320×168 saat
/// popup Izin Dulu terbuka, kembali 48 saat tutup. Region bukan ukuran —
/// window tidak resize, cuma clip area terlihat.
#[cfg(windows)]
pub fn set_pill_morph(hwnd: isize, popup_buka: bool) {
    if studio_aktif() {
        return;
    }
    let (h, radius) = region_geometri(RegionMode::Full, popup_buka);
    unsafe { terapkan_region(hwnd, h, radius) }
}

#[cfg(not(windows))]
pub fn set_pill_morph(_hwnd: isize, _popup_buka: bool) {}

/// E2d dulu menyembunyikan pill begitu jendela utama visible. Dengan morph
/// E1 (pill == jendela utama) aturan itu membuat pill tak pernah terlihat;
/// sekarang pill selalu hidup. Mode StripInvis tetap milik thread hover.
/// Gate fullscreen: pill menyembul strip 6px saat presentasi/game.
#[cfg(windows)]
pub fn sync_pill_dengan_main(pill_hwnd: isize, mode: IdleMode) {
    if studio_aktif() {
        return;
    }
    if mode == IdleMode::StripInvis {
        return; // hover thread yang memutuskan tampil/sembunyi
    }
    set_pill_visible(pill_hwnd, !fullscreen_active(), mode);
}

#[cfg(not(windows))]
pub fn sync_pill_dengan_main(_pill_hwnd: isize, _mode: IdleMode) {}

/// Gate tampilan: jangan ganggu saat user presentasi / game fullscreen d3d.
/// Error query = anggap boleh tampil; gagal query bukan alasan pill hilang.
#[cfg(windows)]
pub fn fullscreen_active() -> bool {
    use windows::Win32::UI::Shell::{QUNS_BUSY, QUNS_RUNNING_D3D_FULL_SCREEN};
    unsafe {
        matches!(
            windows::Win32::UI::Shell::SHQueryUserNotificationState(),
            Ok(s) if s == QUNS_BUSY || s == QUNS_RUNNING_D3D_FULL_SCREEN
        )
    }
}

#[cfg(not(windows))]
pub fn fullscreen_active() -> bool {
    false
}

/// Thread hit-test daemon. Tiap 100ms: kalau kursor di dalam rect pill DAN
/// tombol kiri baru saja turun (edge detect — klik yang ditahan tidak
/// dihitung dua kali) DAN pill visible -> kirim satu pesan klik.
///
/// Anti false positive saat pill tersembunyi: pesan klik HANYA dikirim bila
/// `state.is_visible()`; region strip 6px tetap kena rect, tapi gate visible
/// mencegah klik hantu memicu restore. Fullscreen gate (lihat `Gundukan::
/// attach`) menahan perubahan mode saat user presentasi/game.
#[cfg(windows)]
fn spawn_hit_test(state: std::sync::Arc<GundukanState>, on_click: Sender<()>) {
    use windows::Win32::Foundation::{HWND, POINT, RECT};
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON};
    use windows::Win32::UI::WindowsAndMessaging::{GetCursorPos, GetWindowRect};

    std::thread::Builder::new()
        .name("gundukan-hit-test".into())
        .spawn(move || {
            let mut prev_down = false;
            loop {
                std::thread::sleep(std::time::Duration::from_millis(100));
                unsafe {
                    let mut pos = POINT::default();
                    if GetCursorPos(&mut pos).is_err() {
                        continue;
                    }
                    let mut rect = RECT::default();
                    if GetWindowRect(HWND(state.hwnd() as *mut _), &mut rect).is_err() {
                        continue;
                    }
                    let inside = pos.x >= rect.left
                        && pos.x < rect.right
                        && pos.y >= rect.top
                        && pos.y < rect.bottom;
                    let down = (GetAsyncKeyState(VK_LBUTTON.0 as i32) & 0x8000u16 as i16) != 0;
                    if !studio_aktif() && inside && down && !prev_down && state.is_visible() {
                        let _ = on_click.send(());
                    }
                    prev_down = down;
                }
            }
        })
        .expect("gagal melahirkan thread hit-test Gundukan");
}

#[cfg(windows)]
fn spawn_heartbeat(state: std::sync::Arc<GundukanState>) {
    std::thread::Builder::new()
        .name("gundukan-heartbeat".into())
        .spawn(move || {
            loop {
                std::thread::sleep(std::time::Duration::from_secs(2));
                if !studio_aktif() {
                    assert_topmost(state.hwnd());
                }
            }
        })
        .expect("gagal melahirkan thread detak Gundukan");
}

/// E-vis (kontrak specs.md §6.2b, pola Oyenza "hidden until hover"): thread
/// hover-detek untuk IdleMode::StripInvis. Kursor masuk area pill → muncul
/// penuh; keluar → balik strip 2px tak terlihat. Poll 150ms (dikit lebih
/// lambat dari hit-test klik — hover butuh respons, bukan presisi).
/// Gate: tidak jalan saat fullscreen_active (pill diam, pola sama E1);
/// popup Waiting tidak diganggu (region dipegang set_pill_morph).
#[cfg(windows)]
fn spawn_hover(state: std::sync::Arc<GundukanState>) {
    use windows::Win32::Foundation::{POINT, RECT};
    use windows::Win32::UI::WindowsAndMessaging::{GetCursorPos, GetWindowRect};

    std::thread::Builder::new()
        .name("gundukan-hover".into())
        .spawn(move || {
            // Mem: true = pill tampil penuh karena hover; false = strip invis.
            let mut hover_muncul = false;
            loop {
                std::thread::sleep(std::time::Duration::from_millis(150));
                if state.idle() != IdleMode::StripInvis {
                    continue; // mode Clock: biarkan E1/E2d pegang region
                }
                if studio_aktif() {
                    continue;
                }
                if fullscreen_active() {
                    if hover_muncul {
                        hover_muncul = false;
                        unsafe { set_pill_region3(state.hwnd(), RegionMode::Invis) };
                    }
                    continue;
                }
                unsafe {
                    let mut pos = POINT::default();
                    if GetCursorPos(&mut pos).is_err() {
                        continue;
                    }
                    let mut rect = RECT::default();
                    if GetWindowRect(hwnd_ate(state.hwnd()), &mut rect).is_err() {
                        continue;
                    }
                    let inside = pos.x >= rect.left
                        && pos.x < rect.right
                        && pos.y >= rect.top
                        && pos.y < rect.bottom
                        // hanya strip atas yang relevant untuk hover: area
                        // window penuh tetap ada walau region 2px (hit-test
                        // Windows ikut region, tapi GetWindowRect tidak).
                        && pos.y < rect.top + PILL_H;
                    if inside && !hover_muncul {
                        hover_muncul = true;
                        set_pill_region3(state.hwnd(), RegionMode::Full);
                    } else if !inside && hover_muncul {
                        hover_muncul = false;
                        set_pill_region3(state.hwnd(), RegionMode::Invis);
                    }
                }
            }
        })
        .expect("gagal melahirkan thread hover Gundukan");
}

#[cfg(windows)]
fn hwnd_ate(hwnd: isize) -> windows::Win32::Foundation::HWND {
    windows::Win32::Foundation::HWND(hwnd as *mut _)
}

#[cfg(not(windows))]
fn spawn_hover(_state: std::sync::Arc<GundukanState>) {}

/// Pembungkus tipis: modul-level namespace untuk `Gundukan::attach`.
pub struct Gundukan;

impl Gundukan {
    /// Jelma Gundukan pada jendela yang diberikan (E1: jendela utama morph
    /// jadi pill — 320x48, tanpa decoration, top-center monitor primary).
    /// Menjalankan hit-test thread + thread detak topmost, lalu kembalikan
    /// state. Panggil dari thread UI (komponen utama, via `use_window`).
    #[cfg(windows)]
    pub fn attach(
        window: &dioxus::desktop::tao::window::Window,
        on_click: Sender<()>,
    ) -> std::sync::Arc<GundukanState> {
        use dioxus::desktop::tao::dpi::{LogicalSize, PhysicalPosition};

        // Morph ukuran & dekorasi jendela utama jadi pill.
        STUDIO.store(false, Ordering::Relaxed);
        window.set_resizable(false);
        window.set_decorations(false);
        window.set_inner_size(LogicalSize::new(f64::from(PILL_W), f64::from(PILL_H)));
        window.set_always_on_top(true);

        let Some(hwnd) = hwnd_of(window) else {
            return std::sync::Arc::new(GundukanState::new(0));
        };
        set_gundukan_style(hwnd);

        // Top-center monitor primary, y=0 (di bawah strip taskbar default).
        if let Some(m) = window.primary_monitor() {
            let scale = m.scale_factor();
            let pill_w = (f64::from(PILL_W) * scale).round() as i32;
            let x = (m.size().width as i32 - pill_w) / 2;
            window.set_outer_position(PhysicalPosition::new(x, 0));
        }
        unsafe {
            set_pill_region3(hwnd, RegionMode::Full);
        }

        let state = std::sync::Arc::new(GundukanState::new(hwnd));
        spawn_hit_test(state.clone(), on_click);
        spawn_heartbeat(state.clone());
        spawn_hover(state.clone());
        state
    }

    #[cfg(not(windows))]
    pub fn attach(
        _window: &dioxus::desktop::tao::window::Window,
        _on_click: Sender<()>,
    ) -> std::sync::Arc<GundukanStateStub> {
        std::sync::Arc::new(GundukanStateStub)
    }

    /// Pulihkan jendela utama dari morf pill (kontrak specs.md §6.2a).
    /// Urutan wajib: region dulu (SetWindowRgn NULL), lalu style EX, lalu
    /// decorations + ukuran, terakhir posisi — kebalikan persis `attach`.
    #[cfg(windows)]
    pub fn detach(window: &dioxus::desktop::tao::window::Window) {
        use dioxus::desktop::tao::dpi::{LogicalPosition, LogicalSize};

        if let Some(hwnd) = hwnd_of(window) {
            // 1. Region: hapus clip, area penuh kembali.
            unsafe {
                use windows::Win32::Foundation::HWND;
                use windows::Win32::Graphics::Gdi::SetWindowRgn;
                SetWindowRgn(
                    HWND(hwnd as *mut _),
                    windows::Win32::Graphics::Gdi::HRGN::default(),
                    windows::Win32::Foundation::TRUE,
                );
            }
            // Cache region ikut gugur: tanpa ini, tutup_studio memanggil
            // set_pill_region3(Full) yang early-return karena cache masih
            // (hwnd, 48) — window kembali tanpa region dan tidak ter-clip.
            REGION_HWND.store(0, Ordering::Relaxed);
            // 2. Style: hapus EX flags pill (baca-modif-tulis, bukan overwrite).
            unsafe {
                use windows::Win32::Foundation::HWND;
                use windows::Win32::UI::WindowsAndMessaging::{
                    GWL_EXSTYLE, GetWindowLongPtrW, SetWindowLongPtrW, WS_EX_NOACTIVATE,
                    WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
                };
                let h = HWND(hwnd as *mut _);
                let style = GetWindowLongPtrW(h, GWL_EXSTYLE);
                SetWindowLongPtrW(
                    h,
                    GWL_EXSTYLE,
                    style
                        & !(WS_EX_NOACTIVATE.0 as isize)
                        & !(WS_EX_TOOLWINDOW.0 as isize)
                        & !(WS_EX_TOPMOST.0 as isize),
                );
            }
            window.set_always_on_top(false);
        }
        // 3. Decorations + ukuran studio (design.md §4): dashboard penuh.
        window.set_resizable(true);
        window.set_decorations(true);
        window.set_inner_size(LogicalSize::new(480.0, 640.0));
        // 4. Posisi: top-center monitor primary, sedikit turun dari tepi.
        if let Some(m) = window.primary_monitor() {
            let scale = m.scale_factor();
            let w = (480.0 * scale).round() as i32;
            window.set_outer_position(LogicalPosition::new(
                f64::from((m.size().width as i32 - w) / 2) / scale,
                80.0,
            ));
        } else {
            window.set_outer_position(LogicalPosition::new(480.0, 80.0));
        }
    }

    /// Lepas dari region pill: dashboard bisa diklik (dipicu klik Gundukan).
    #[cfg(windows)]
    pub fn buka_studio(window: &dioxus::desktop::tao::window::Window) {
        STUDIO.store(true, Ordering::Relaxed);
        Self::detach(window);
    }

    #[cfg(not(windows))]
    pub fn buka_studio(_window: &dioxus::desktop::tao::window::Window) {}

    /// Kembali ke Gundukan tanpa melahirkan thread baru (attach hanya sekali).
    #[cfg(windows)]
    pub fn tutup_studio(window: &dioxus::desktop::tao::window::Window, state: &GundukanState) {
        use dioxus::desktop::tao::dpi::{LogicalSize, PhysicalPosition};

        window.set_resizable(false);
        window.set_decorations(false);
        window.set_always_on_top(true);
        window.set_inner_size(LogicalSize::new(f64::from(PILL_W), f64::from(PILL_H)));
        if let Some(m) = window.primary_monitor() {
            let scale = m.scale_factor();
            let pill_w = (f64::from(PILL_W) * scale).round() as i32;
            window.set_outer_position(PhysicalPosition::new(
                (m.size().width as i32 - pill_w) / 2,
                0,
            ));
        }
        state.visible.store(true, Ordering::Relaxed);
        STUDIO.store(false, Ordering::Relaxed);
        unsafe {
            set_pill_region3(state.hwnd(), RegionMode::Full);
        }
        window.set_focus();
    }

    #[cfg(not(windows))]
    pub fn tutup_studio(
        _window: &dioxus::desktop::tao::window::Window,
        _state: &GundukanStateStub,
    ) {
    }

    #[cfg(not(windows))]
    pub fn detach(_window: &dioxus::desktop::tao::window::Window) {}
}

#[cfg(not(windows))]
/// Stub state lintas platform: cukup agar API main.rs compile.
pub struct GundukanStateStub {
    idle_mode: AtomicIdleMode,
}
#[cfg(not(windows))]
impl GundukanStateStub {
    pub fn hwnd(&self) -> isize {
        0
    }
    pub fn is_visible(&self) -> bool {
        false
    }
    pub fn set_visible(&self, _visible: bool) {}
    pub fn idle_mode(&self) -> IdleMode {
        self.idle_mode.load()
    }
    pub fn set_idle_mode(&self, _mode: IdleMode) {}
    fn idle(&self) -> IdleMode {
        self.idle_mode.load()
    }
}

/// HWND dari tao Window — dua jalur: tao punya `hwnd()` (dioxus-desktop re-export),
/// fallback raw-window-handle kalau API tidak terekspos.
#[cfg(windows)]
fn hwnd_of(window: &dioxus::desktop::tao::window::Window) -> Option<isize> {
    // dioxus-desktop 0.7 mengaktifkan tao dengan feature rwh_05 (bukan rwh_06),
    // jadi pakai trait HasRawWindowHandle dari raw-window-handle 0.5.
    use raw_window_handle::{HasRawWindowHandle, RawWindowHandle};
    match window.raw_window_handle() {
        RawWindowHandle::Win32(h) => Some(h.hwnd as isize),
        _ => None,
    }
}

#[cfg(windows)]
pub fn toggle_always_on_top(window: &dioxus::desktop::tao::window::Window) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        GWL_EXSTYLE, GetWindowLongPtrW, SetWindowLongPtrW, WS_EX_TOPMOST,
    };

    let Some(raw) = hwnd_of(window) else { return };
    let hwnd = HWND(raw as *mut _);
    unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let next = style & (WS_EX_TOPMOST.0 as isize) == 0;
        let style = if next {
            style | (WS_EX_TOPMOST.0 as isize)
        } else {
            style & !(WS_EX_TOPMOST.0 as isize)
        };
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style);
    }
}

#[cfg(not(windows))]
pub fn toggle_always_on_top(_window: &dioxus::desktop::tao::window::Window) {}

// tao set transparansi hanya saat build window; runtime-set menunggu rebuild API yang stabil.
pub fn set_transparent(_window: &dioxus::desktop::tao::window::Window, _transparent: bool) {}

#[cfg(windows)]
pub fn set_clickthrough(window: &dioxus::desktop::tao::window::Window, enabled: bool) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        GWL_EXSTYLE, GetWindowLongPtrW, SetWindowLongPtrW, WS_EX_LAYERED, WS_EX_TRANSPARENT,
    };

    let Some(raw) = hwnd_of(window) else { return };
    let hwnd = HWND(raw as *mut _);
    unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let style = if enabled {
            style | (WS_EX_TRANSPARENT.0 as isize) | (WS_EX_LAYERED.0 as isize)
        } else {
            style & !(WS_EX_TRANSPARENT.0 as isize)
        };
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style);
    }
}

#[cfg(not(windows))]
pub fn set_clickthrough(_window: &dioxus::desktop::tao::window::Window, _enabled: bool) {}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn region_geometri_konsisten_dengan_konstanta() {
        assert_eq!(region_geometri(RegionMode::Full, false), (PILL_H, 24));
        assert_eq!(region_geometri(RegionMode::Peek, false), (PEEK_H, 6));
        assert_eq!(
            region_geometri(RegionMode::Invis, false),
            (STRIP_INVIS_H, 2)
        );
        // Popup menang atas mode apa pun: morph 320×168.
        assert_eq!(region_geometri(RegionMode::Full, true), (168, 24));
        assert_eq!(region_geometri(RegionMode::Invis, true), (168, 24));
    }

    #[test]
    fn region_selalu_selebar_pill() {
        // Region clip memakai PILL_W tetap; hover tidak boleh hilang saat
        // tinggi berubah (kontrak §6.2b).
        assert_eq!(PILL_W, 320);
        const {
            assert!(PILL_H > PEEK_H && PEEK_H > STRIP_INVIS_H);
        }
    }
}
