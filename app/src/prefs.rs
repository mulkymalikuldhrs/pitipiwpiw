//! Preferensi visual Gundukan — persist lokal, on-device murni (ADR 0003 §3.3).
//! E-vis tahap 2 (kontrak specs.md §6.2b): mode idle Clock↔StripInvis dipilih
//! user, tersimpan di file JSON kecil; tidak ada cloud, tidak ada telemetri.
//!
//! Lokasi: `%APPDATA%\Pitipiwpiw\gundukan.json` (pola data lokal ala referensi
//! Oyenza — folder per-app, satu file, tanpa account).
#![allow(dead_code)]

use std::path::PathBuf;

use crate::overlay::IdleMode;

/// Path file preferensi: `%APPDATA%\Pitipiwpiw\gundukan.json`.
/// Fallback: folder current dir saat APPDATA tak ada (test/non-Windows).
#[cfg(windows)]
fn path_prefs() -> PathBuf {
    std::env::var_os("APPDATA")
        .map(|d| PathBuf::from(d).join("Pitipiwpiw").join("gundukan.json"))
        .unwrap_or_else(|| PathBuf::from("gundukan.json"))
}

#[cfg(not(windows))]
fn path_prefs() -> PathBuf {
    PathBuf::from("gundukan.json")
}

/// Preferensi yang dipersist (E-vis tahap 2).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, Default)]
pub struct GundukanPrefs {
    /// Mode idle pill: "clock" (default) | "strip" (hidden until hover).
    pub idle_mode: Option<String>,
    /// Tetap di atas saat app fullscreen (default false = sembunyi, kontrak §6.2b).
    #[serde(default)]
    pub fullscreen_stay: bool,
}

impl GundukanPrefs {
    /// Baca dari disk; file rusak/absen = default (Clock) — no-panic.
    pub fn load() -> Self {
        match std::fs::read_to_string(path_prefs()) {
            Ok(s) => serde_json::from_str(&s).unwrap_or_default(),
            Err(_) => Self::default(),
        }
    }

    /// Simpan ke disk; folder dibuat otomatis. Error = biarkan (preferensi
    /// hilang saat reboot bukan alasan crash).
    pub fn save(&self) {
        let p = path_prefs();
        if let Some(dir) = p.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(s) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(p, s);
        }
    }

    /// Mode idle tersimpan; default Clock bila belum pernah diset.
    pub fn idle_mode(&self) -> IdleMode {
        match self.idle_mode.as_deref() {
            Some("strip") => IdleMode::StripInvis,
            _ => IdleMode::Clock,
        }
    }

    pub fn set_idle_mode(&mut self, m: IdleMode) {
        self.idle_mode = Some(
            match m {
                IdleMode::Clock => "clock",
                IdleMode::StripInvis => "strip",
            }
            .to_string(),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idle_mode_default_clock() {
        let p = GundukanPrefs::default();
        assert_eq!(p.idle_mode(), IdleMode::Clock);
    }

    #[test]
    fn idle_mode_roundtrip_strip() {
        let mut p = GundukanPrefs::default();
        p.set_idle_mode(IdleMode::StripInvis);
        assert_eq!(p.idle_mode(), IdleMode::StripInvis);
        assert_eq!(p.idle_mode.as_deref(), Some("strip"));
    }

    #[test]
    fn json_bekas_tidak_panic() {
        let p: GundukanPrefs = serde_json::from_str("{rusak").unwrap_or_default();
        assert_eq!(p.idle_mode(), IdleMode::Clock);
    }

    #[test]
    fn fullscreen_stay_default_false_dan_roundtrip() {
        let p = GundukanPrefs::default();
        assert!(!p.fullscreen_stay);
        let p2 = GundukanPrefs {
            fullscreen_stay: true,
            ..Default::default()
        };
        let s = serde_json::to_string(&p2).unwrap();
        let p3: GundukanPrefs = serde_json::from_str(&s).unwrap();
        assert!(p3.fullscreen_stay);
        // JSON lama tanpa field = default false (serde default).
        let lama: GundukanPrefs = serde_json::from_str("{\"idle_mode\":\"clock\"}").unwrap();
        assert!(!lama.fullscreen_stay);
    }
}
