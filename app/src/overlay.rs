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

/// Status Gundukan: hwnd pill + mode visible (dibaca thread hit-test).
pub struct GundukanState {
    hwnd: isize,
    visible: AtomicBool,
}

impl GundukanState {
    #[cfg(windows)]
    fn new(hwnd: isize) -> Self {
        Self {
            hwnd,
            visible: AtomicBool::new(true),
        }
    }

    pub fn hwnd(&self) -> isize {
        self.hwnd
    }

    pub fn is_visible(&self) -> bool {
        self.visible.load(Ordering::Relaxed)
    }

    /// Tampilkan atau sembunyikan pill (menyembul 6px saat tersembunyi).
    #[cfg(windows)]
    pub fn set_visible(&self, visible: bool) {
        self.visible.store(visible, Ordering::Relaxed);
        unsafe {
            set_pill_region(self.hwnd, visible);
        }
    }

    #[cfg(not(windows))]
    pub fn set_visible(&self, _visible: bool) {}
}

#[cfg(windows)]
unsafe fn set_pill_region(hwnd: isize, visible: bool) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::Graphics::Gdi::{CreateRoundRectRgn, SetWindowRgn};

    let (h, radius) = if visible { (PILL_H, 24) } else { (PEEK_H, 6) };
    unsafe {
        let hrgn = CreateRoundRectRgn(0, 0, PILL_W, h, radius, radius);
        SetWindowRgn(HWND(hwnd as *mut _), hrgn, windows::Win32::Foundation::TRUE);
    }
    // Region sengaja tidak di-free: begitu SetWindowRgn sukses, Windows yang
    // memilikinya (lifetime = window). Free manual = double-free.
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

/// Terlihat via SetWindowRgn: full pill vs strip 6px (pola Alice).
#[cfg(windows)]
pub fn set_pill_visible(hwnd: isize, visible: bool) {
    unsafe {
        set_pill_region(hwnd, visible);
    }
}

#[cfg(not(windows))]
pub fn set_pill_visible(_hwnd: isize, _visible: bool) {}

/// Morph popup (kontrak E2 langkah 6): region pill 320×48 → 320×168 saat
/// popup Izin Dulu terbuka, kembali 48 saat tutup. Region bukan ukuran —
/// window tidak resize, cuma clip area terlihat.
#[cfg(windows)]
pub fn set_pill_morph(hwnd: isize, popup_buka: bool) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::Graphics::Gdi::{CreateRoundRectRgn, SetWindowRgn};

    const POPUP_H: i32 = 168;
    let h = if popup_buka { POPUP_H } else { PILL_H };
    let radius = 24;
    unsafe {
        let hrgn = CreateRoundRectRgn(0, 0, PILL_W, h, radius, radius);
        SetWindowRgn(HWND(hwnd as *mut _), hrgn, windows::Win32::Foundation::TRUE);
    }
}

#[cfg(not(windows))]
pub fn set_pill_morph(_hwnd: isize, _popup_buka: bool) {}

/// E2d (kontrak specs.md §6.2a): pill hanya hidup saat jendela utama
/// minimized; begitu main visible, pill disembunyikan (region strip 6px).
/// Poll 500ms dari main.rs di thread ringan; region sengaja tidak
/// memengaruhi AtomicBool visible — gate hit-test tetap milik GundukanState.
#[cfg(windows)]
pub fn sync_pill_dengan_main(pill_hwnd: isize) {
    // Morph E1: pill == jendela utama, jadi cek IsIconic langsung.
    let seharusnya = is_main_minimized(pill_hwnd);
    set_pill_visible(pill_hwnd, seharusnya);
}

/// Cek IsIconic pada window (morph E1: pill == main window).
#[cfg(windows)]
fn is_main_minimized(hwnd: isize) -> bool {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::IsIconic;
    unsafe { IsIconic(HWND(hwnd as *mut _)).as_bool() }
}

#[cfg(not(windows))]
pub fn sync_pill_dengan_main(_pill_hwnd: isize) {}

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
                    if inside && down && !prev_down && state.is_visible() {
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
                assert_topmost(state.hwnd());
            }
        })
        .expect("gagal melahirkan thread detak Gundukan");
}

#[cfg(not(windows))]
fn spawn_heartbeat(_state: std::sync::Arc<GundukanState>) {}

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
            set_pill_region(hwnd, true);
        }

        let state = std::sync::Arc::new(GundukanState::new(hwnd));
        spawn_hit_test(state.clone(), on_click);
        spawn_heartbeat(state.clone());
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
        // 3. Decorations + ukuran default app (design.md §4: 815x77 logis).
        window.set_resizable(true);
        window.set_decorations(true);
        window.set_inner_size(LogicalSize::new(815.0, 77.0));
        // 4. Posisi normal kembali.
        window.set_outer_position(LogicalPosition::new(480.0, 0.0));
    }

    #[cfg(not(windows))]
    pub fn detach(_window: &dioxus::desktop::tao::window::Window) {}
}

#[cfg(not(windows))]
/// Stub state lintas platform: cukup agar API main.rs compile.
pub struct GundukanStateStub;
#[cfg(not(windows))]
impl GundukanStateStub {
    pub fn hwnd(&self) -> isize {
        0
    }
    pub fn is_visible(&self) -> bool {
        false
    }
    pub fn set_visible(&self, _visible: bool) {}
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
