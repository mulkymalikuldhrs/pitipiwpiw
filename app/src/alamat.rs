//! Alamat layanan (Pintu Pipipiw + Kandang) yang bisa diatur user.
//!
//! Urutan menang: argumen CLI > file config (`gundukan.json`) > bawaan.
//! Semua alamat wajib loopback (kontrak ADR 0002 §3.3) — client menolak
//! host lain, jadi UI menolaknya lebih awal dengan pesan yang jelas.

use crate::gateway;
use crate::prefs::GundukanPrefs;

pub const PINTU_BAWAAN: &str = "http://127.0.0.1:42617";
pub const KANDANG_BAWAAN: &str = "http://127.0.0.1:7420";

pub const FLAG_PINTU: &str = "--pintu-url";
pub const FLAG_KANDANG: &str = "--kandang-url";

/// Alamat efektif untuk satu sesi.
#[derive(Debug, Clone, PartialEq)]
pub struct Alamat {
    pub pintu: String,
    pub kandang: String,
}

/// Validasi + normalisasi (buang slash akhir). Loopback saja.
pub fn validasi(url: &str) -> Result<String, String> {
    let url = url.trim();
    if url.is_empty() {
        return Err("alamat kosong".to_string());
    }
    gateway::assert_loopback_url(url).map_err(|e| e.to_string())?;
    Ok(url.trim_end_matches('/').to_string())
}

/// Parse flag `--pintu-url <URL>` / `--pintu-url=<URL>` (idem kandang).
/// Argumen lain diabaikan. Nilai terakhir menang bila flag diulang.
pub fn dari_args(args: &[String]) -> (Option<String>, Option<String>) {
    let mut pintu = None;
    let mut kandang = None;
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        for (flag, slot) in [(FLAG_PINTU, &mut pintu), (FLAG_KANDANG, &mut kandang)] {
            if let Some(nilai) = arg.strip_prefix(&format!("{flag}=")) {
                *slot = Some(nilai.to_string());
            } else if arg == flag
                && let Some(nilai) = args.get(i + 1)
            {
                *slot = Some(nilai.clone());
                i += 1;
            }
        }
        i += 1;
    }
    (pintu, kandang)
}

fn pilih(
    nama: &str,
    cli: Option<String>,
    file: Option<String>,
    bawaan: &str,
    catatan: &mut Vec<String>,
) -> String {
    for (asal, nilai) in [("CLI", cli), ("config", file)] {
        if let Some(nilai) = nilai {
            match validasi(&nilai) {
                Ok(url) => return url,
                Err(e) => catatan.push(format!("{nama} dari {asal} ditolak: {e}")),
            }
        }
    }
    bawaan.to_string()
}

/// Resolusi alamat + catatan penolakan (ditampilkan di jendela, bukan crash).
pub fn resolve(prefs: &GundukanPrefs, args: &[String]) -> (Alamat, Vec<String>) {
    let (cli_pintu, cli_kandang) = dari_args(args);
    let mut catatan = Vec::new();
    let pintu = pilih(
        "Pintu Pipipiw",
        cli_pintu,
        prefs.pintu_url.clone(),
        PINTU_BAWAAN,
        &mut catatan,
    );
    let kandang = pilih(
        "Kandang",
        cli_kandang,
        prefs.kandang_url.clone(),
        KANDANG_BAWAAN,
        &mut catatan,
    );
    (Alamat { pintu, kandang }, catatan)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn bawaan_saat_config_kosong() {
        let (a, catatan) = resolve(&GundukanPrefs::default(), &[]);
        assert_eq!(a.pintu, PINTU_BAWAAN);
        assert_eq!(a.kandang, KANDANG_BAWAAN);
        assert!(catatan.is_empty());
    }

    #[test]
    fn config_dipakai_bila_cli_absen() {
        let prefs = GundukanPrefs {
            pintu_url: Some("http://127.0.0.1:5000/".into()),
            kandang_url: Some("http://localhost:7000".into()),
            ..Default::default()
        };
        let (a, catatan) = resolve(&prefs, &[]);
        assert_eq!(a.pintu, "http://127.0.0.1:5000");
        assert_eq!(a.kandang, "http://localhost:7000");
        assert!(catatan.is_empty());
    }

    #[test]
    fn cli_menang_atas_config_dua_bentuk_flag() {
        let prefs = GundukanPrefs {
            pintu_url: Some("http://127.0.0.1:5000".into()),
            ..Default::default()
        };
        let (a, _) = resolve(
            &prefs,
            &args(&[
                "--pintu-url=http://127.0.0.1:6000",
                "--kandang-url",
                "http://127.0.0.1:7000",
                "--abaikan",
            ]),
        );
        assert_eq!(a.pintu, "http://127.0.0.1:6000");
        assert_eq!(a.kandang, "http://127.0.0.1:7000");
    }

    #[test]
    fn cli_invalid_ditolak_lalu_pakai_config() {
        let prefs = GundukanPrefs {
            kandang_url: Some("http://127.0.0.1:7000".into()),
            ..Default::default()
        };
        let (a, catatan) = resolve(&prefs, &args(&["--kandang-url", "http://evil.com:7420"]));
        assert_eq!(a.kandang, "http://127.0.0.1:7000");
        assert_eq!(catatan.len(), 1);
        assert!(catatan[0].contains("non-loopback"), "{catatan:?}");
    }

    #[test]
    fn config_invalid_jatuh_ke_bawaan() {
        let prefs = GundukanPrefs {
            pintu_url: Some("ftp://127.0.0.1:42617".into()),
            ..Default::default()
        };
        let (a, catatan) = resolve(&prefs, &[]);
        assert_eq!(a.pintu, PINTU_BAWAAN);
        assert_eq!(catatan.len(), 1);
    }

    #[test]
    fn validasi_normalisasi_slash_dan_kosong() {
        assert_eq!(
            validasi(" http://127.0.0.1:42617/ ").unwrap(),
            "http://127.0.0.1:42617"
        );
        assert!(validasi("").is_err());
        assert!(validasi("http://10.0.0.2:42617").is_err());
    }
}
