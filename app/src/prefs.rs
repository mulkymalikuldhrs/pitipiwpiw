//! Preferensi visual Gundukan — persist lokal, on-device murni (ADR 0003 §3.3).
//! E-vis tahap 2 (kontrak specs.md §6.2b): mode idle Clock↔StripInvis dipilih
//! user, tersimpan di file JSON kecil; tidak ada cloud, tidak ada telemetri.
//!
//! Lokasi: `%APPDATA%\Pitipiwpiw\gundukan.json` (pola data lokal ala referensi
//! Oyenza — folder per-app, satu file, tanpa account).
#![allow(dead_code)]

use std::path::PathBuf;

use crate::overlay::IdleMode;

/// Folder data aplikasi. `PITIPIWPIW_DATA_DIR` menimpa `%APPDATA%` (dipakai
/// test); fallback terakhir = temp dir, bukan current dir — file user tidak
/// boleh lahir di folder repo (AuditSecurity).
pub(crate) fn data_dir() -> PathBuf {
    std::env::var_os("PITIPIWPIW_DATA_DIR")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("APPDATA").map(|d| PathBuf::from(d).join("Pitipiwpiw")))
        .unwrap_or_else(|| std::env::temp_dir().join("Pitipiwpiw"))
}

fn path_prefs() -> PathBuf {
    data_dir().join("gundukan.json")
}

/// Tulis atomik: tulis ke `.tmp` lalu rename. `fs::write` langsung bisa
/// meninggalkan JSON setengah jadi bila proses mati di tengah (AuditSecurity).
fn simpan_ke(p: &std::path::Path, prefs: &GundukanPrefs) -> std::io::Result<()> {
    let s = serde_json::to_string_pretty(prefs)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    if let Some(dir) = p.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = p.with_extension("json.tmp");
    std::fs::write(&tmp, s)?;
    std::fs::rename(&tmp, p)
}

fn muat_dari(p: &std::path::Path) -> GundukanPrefs {
    std::fs::read_to_string(p)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

/// Preferensi yang dipersist (E-vis tahap 2).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, Default)]
pub struct GundukanPrefs {
    /// Mode idle pill: "clock" (default) | "strip" (hidden until hover).
    pub idle_mode: Option<String>,
    /// Tetap di atas saat app fullscreen (default false = sembunyi, kontrak §6.2b).
    #[serde(default)]
    pub fullscreen_stay: bool,
    /// Alamat Pintu Pipipiw pilihan user (None = bawaan).
    #[serde(default)]
    pub pintu_url: Option<String>,
    /// Alamat Kandang pilihan user (None = bawaan).
    #[serde(default)]
    pub kandang_url: Option<String>,
    /// Bahasa UI: "id" (default) | "en".
    #[serde(default)]
    pub bahasa: Option<String>,
}

impl GundukanPrefs {
    /// Baca dari disk; file rusak/absen = default (Clock) — no-panic.
    pub fn load() -> Self {
        muat_dari(&path_prefs())
    }

    /// Simpan ke disk; folder dibuat otomatis. Error = biarkan (preferensi
    /// hilang saat reboot bukan alasan crash).
    pub fn save(&self) {
        let _ = simpan_ke(&path_prefs(), self);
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

    /// Bahasa tersimpan; default Indonesia.
    pub fn bahasa(&self) -> crate::bahasa::Bahasa {
        crate::bahasa::Bahasa::dari_pref(self.bahasa.as_deref())
    }

    pub fn set_bahasa(&mut self, b: crate::bahasa::Bahasa) {
        self.bahasa = Some(b.kode().to_string());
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
    fn simpan_atomik_roundtrip_tanpa_tmp() {
        let dir = std::env::temp_dir().join(format!("pitipiwpiw-prefs-{}", std::process::id()));
        let p = dir.join("gundukan.json");
        let mut prefs = GundukanPrefs::default();
        prefs.set_idle_mode(IdleMode::StripInvis);
        prefs.fullscreen_stay = true;
        simpan_ke(&p, &prefs).unwrap();
        let balik = muat_dari(&p);
        assert_eq!(balik.idle_mode(), IdleMode::StripInvis);
        assert!(balik.fullscreen_stay);
        assert!(
            !p.with_extension("json.tmp").exists(),
            "tmp harus di-rename"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn muat_file_absen_default_clock() {
        let p = std::env::temp_dir().join("pitipiwpiw-tidak-ada/gundukan.json");
        assert_eq!(muat_dari(&p).idle_mode(), IdleMode::Clock);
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
