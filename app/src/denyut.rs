//! Denyut v0 — feedback loop personalisasi on-device murni (ADR 0003 §3,
//! kontrak specs.md §6.3). Setiap interaksi user dengan Gundukan = label
//! implisit yang membentuk model preferensi E4 (smart alarm 3 lapis).
//!
//! Sinyal (Memo `Yes / Not now / Stop asking`):
//! - `Klik`      — accept, naikkan skor (E4)
//! - `Dismiss`   — "not now", turunkan skor, coba lagi nanti
//! - `StopAsking`— matikan fitur secara permanen
//!
//! Format: JSONL append-only, satu event per baris, di
//! `%APPDATA%\Pitipiwpiw\denyut.jsonl`. Tidak ada cloud, tidak ada telemetri;
//! koreksi user = hapus/edit file (legible & correctable, ADR 0003 §3.3).
#![allow(dead_code)]

use std::io::Write;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

/// Jenis sinyal feedback (ADR 0003 §3, Memo pattern).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Sinyal {
    /// Accept — user klik pill / buka sugesti.
    Klik,
    /// Not now — user tolak sementara.
    Dismiss,
    /// Stop asking — matikan fitur secara permanen.
    StopAsking,
}

/// Satu event feedback, append-only. Waktu = epoch detik (on-device, tanpa
/// zona waktu; E4 mengagregasi per jam dari sini).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct EventDenyut {
    /// Epoch detik saat sinyal tercatat.
    pub saat: u64,
    /// Jenis sinyal.
    pub sinyal: Sinyal,
    /// Kategori sugesti/fitur terkait (mis. "izin_dulu", "cek_napas").
    /// Bebas teks; konsistensi tanggung jawab pemanggil (E4).
    #[serde(default)]
    pub kategori: String,
    /// Konteks ringkas opsional (mis. hash approval) — tanpa secrets.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub konteks: String,
}

/// Path file event: `%APPDATA%\Pitipiwpiw\denyut.jsonl`.
/// Fallback: folder current dir saat APPDATA tak ada (test/non-Windows).
#[cfg(windows)]
pub fn path_denyut() -> PathBuf {
    std::env::var_os("APPDATA")
        .map(|d| PathBuf::from(d).join("Pitipiwpiw").join("denyut.jsonl"))
        .unwrap_or_else(|| PathBuf::from("denyut.jsonl"))
}

#[cfg(not(windows))]
pub fn path_denyut() -> PathBuf {
    PathBuf::from("denyut.jsonl")
}

/// Catat satu event: append satu baris JSON + newline. Folder dibuat
/// otomatis. Error = diam (denyut hilang bukan alasan crash UI — pola sama
/// `GundukanPrefs::save`).
pub fn catat(sinyal: Sinyal, kategori: &str, konteks: &str) {
    let ev = EventDenyut {
        saat: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0),
        sinyal,
        kategori: kategori.to_string(),
        konteks: konteks.to_string(),
    };
    let p = path_denyut();
    if let Some(dir) = p.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let buka = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&p);
    let line = serde_json::to_string(&ev);
    if let (Ok(mut f), Ok(line)) = (buka, line) {
        let _ = f.write_all(line.as_bytes());
        let _ = f.write_all(b"\n");
    }
}

/// Baca semua event; baris rusak dilewati (append-only tahan crash).
pub fn baca_semua() -> Vec<EventDenyut> {
    std::fs::read_to_string(path_denyut())
        .map(|isi| {
            isi.lines()
                .filter_map(|l| serde_json::from_str(l).ok())
                .collect()
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn event_serde_roundtrip() {
        let ev = EventDenyut {
            saat: 1_700_000_000,
            sinyal: Sinyal::Klik,
            kategori: "izin_dulu".into(),
            konteks: "abc12345".into(),
        };
        let s = serde_json::to_string(&ev).unwrap();
        let kembali: EventDenyut = serde_json::from_str(&s).unwrap();
        assert_eq!(ev, kembali);
    }

    #[test]
    fn sinyal_snake_case() {
        // Kontrak file: nama sinyal snake_case di disk.
        assert_eq!(
            serde_json::to_string(&Sinyal::StopAsking).unwrap(),
            "\"stop_asking\""
        );
        let s: Sinyal = serde_json::from_str("\"dismiss\"").unwrap();
        assert_eq!(s, Sinyal::Dismiss);
    }

    #[test]
    fn baca_semua_tahan_baris_rusak() {
        // File rusak/absen = kosong, bukan panic (pola no-panic prefs.rs).
        // Simulasi parser: baris rusak di antara baris valid dilewati.
        let valid = EventDenyut {
            saat: 1,
            sinyal: Sinyal::Dismiss,
            kategori: "cek_napas".into(),
            konteks: String::new(),
        };
        let campur = format!(
            "{{rusak\n{}\nbaris busuk\n",
            serde_json::to_string(&valid).unwrap()
        );
        let hasil: Vec<EventDenyut> = campur
            .lines()
            .filter_map(|l| serde_json::from_str(l).ok())
            .collect();
        assert_eq!(hasil, vec![valid]);
    }

    #[test]
    fn baca_semua_file_absen_kosong() {
        // Path tak mungkin ada utk nama file unik per test-run; cukup buktikan
        // tidak panic dan bertipe benar.
        let v = std::fs::read_to_string("denyut-tidak-ada-xyz.jsonl")
            .map(|isi| {
                isi.lines()
                    .filter_map(|l| serde_json::from_str::<EventDenyut>(l).ok())
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        assert!(v.is_empty());
    }
}
