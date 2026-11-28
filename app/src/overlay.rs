//! Mode Tempel & Mode Tembus — overlay helpers. Kontrak: docs/specs.md.
//! Mode Tempel = always-on-top; Mode Tembus = klik lolos ke jendela di bawah.
//!
//! Skeleton fase D: belum semua dipanggil dari UI. dead_code di-allow sampai
//! Gundukan (ADR 0003 fase E1) memakai fungsi-fungsi ini.
#![allow(dead_code)]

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
