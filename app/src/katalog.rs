#![allow(dead_code)]
//! Katalog lokal: skills dan plugin yang terpasang di mesin ini.
//! Semua pembacaan read-only — UI hanya menampilkan, tidak menjalankan.
//! Sumber:
//! - skills: `%APPDATA%\Pitipiwpiw\skills`, `~/.omp/agent/managed-skills`,
//!   `~/.agents/skills` (satu subfolder per skill, berisi SKILL.md)
//! - plugin: `%APPDATA%\Pitipiwpiw\plugins` (satu subfolder per plugin,
//!   berisi plugin.json dengan `name` + `description`)

use std::path::{Path, PathBuf};

use crate::prefs;

#[derive(Debug, Clone, PartialEq)]
pub struct KatalogItem {
    pub nama: String,
    pub deskripsi: String,
    pub sumber: String,
}

/// Folder skill yang dipindai, urut prioritas. Folder yang tidak ada dilewati.
pub fn folder_skills() -> Vec<PathBuf> {
    let mut v = vec![prefs::data_dir().join("skills")];
    if let Some(home) = std::env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(PathBuf::from))
    {
        v.push(home.join(".omp/agent/managed-skills"));
        v.push(home.join(".agents/skills"));
    }
    v
}

pub fn folder_plugin() -> PathBuf {
    prefs::data_dir().join("plugins")
}

/// Ambil `name` + `description` dari frontmatter YAML sederhana. Tanpa parser
/// YAML penuh: hanya dua kunci itu yang dipakai UI, nilai satu baris.
fn frontmatter(isi: &str) -> (Option<String>, Option<String>) {
    let mut nama = None;
    let mut deskripsi = None;
    let mut baris = isi.lines();
    if baris.next().map(str::trim) != Some("---") {
        return (nama, deskripsi);
    }
    for l in baris {
        if l.trim() == "---" {
            break;
        }
        let Some((k, v)) = l.split_once(':') else {
            continue;
        };
        let v = v.trim().trim_matches('"').trim_matches('\'');
        match k.trim() {
            "name" if !v.is_empty() => nama = Some(v.to_string()),
            "description" if !v.is_empty() => deskripsi = Some(v.to_string()),
            _ => {}
        }
    }
    (nama, deskripsi)
}

/// Satu subfolder = satu skill. Folder tanpa SKILL.md diabaikan.
pub fn pindai_skills(dirs: &[PathBuf]) -> Vec<KatalogItem> {
    let mut out = Vec::new();
    for dir in dirs {
        let Ok(entries) = std::fs::read_dir(dir) else {
            continue;
        };
        for e in entries.flatten() {
            let p = e.path();
            if !p.is_dir() {
                continue;
            }
            let Ok(isi) = std::fs::read_to_string(p.join("SKILL.md")) else {
                continue;
            };
            let (fm_nama, fm_desc) = frontmatter(&isi);
            let nama = fm_nama
                .or_else(|| p.file_name().map(|s| s.to_string_lossy().into_owned()))
                .unwrap_or_default();
            if nama.is_empty() {
                continue;
            }
            out.push(KatalogItem {
                nama,
                deskripsi: fm_desc.unwrap_or_default(),
                sumber: p.display().to_string(),
            });
        }
    }
    out.sort_by(|a, b| a.nama.cmp(&b.nama));
    out.dedup_by(|a, b| a.nama == b.nama);
    out
}

/// Plugin = subfolder berisi `plugin.json` (`name`, `description`).
pub fn pindai_plugin(dir: &Path) -> Vec<KatalogItem> {
    let mut out = Vec::new();
    let Ok(entries) = std::fs::read_dir(dir) else {
        return out;
    };
    for e in entries.flatten() {
        let p = e.path();
        if !p.is_dir() {
            continue;
        }
        let Ok(isi) = std::fs::read_to_string(p.join("plugin.json")) else {
            continue;
        };
        let Ok(v) = serde_json::from_str::<serde_json::Value>(&isi) else {
            continue;
        };
        let nama = v
            .get("name")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        if nama.is_empty() {
            continue;
        }
        out.push(KatalogItem {
            nama,
            deskripsi: v
                .get("description")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string(),
            sumber: p.display().to_string(),
        });
    }
    out.sort_by(|a, b| a.nama.cmp(&b.nama));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(nama: &str) -> PathBuf {
        let d =
            std::env::temp_dir().join(format!("pitipiwpiw-katalog-{}-{nama}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn frontmatter_baca_nama_dan_deskripsi() {
        let (n, d) = frontmatter("---\nname: riset\nx: y\ndescription: 'Cari sumber'\n---\n# isi");
        assert_eq!(n.as_deref(), Some("riset"));
        assert_eq!(d.as_deref(), Some("Cari sumber"));
    }

    #[test]
    fn pindai_skills_subfolder_dengan_skill_md() {
        let dir = tmp("skills");
        std::fs::create_dir_all(dir.join("alfa")).unwrap();
        std::fs::write(
            dir.join("alfa/SKILL.md"),
            "---\nname: alfa\ndescription: skill pertama\n---\n",
        )
        .unwrap();
        std::fs::create_dir_all(dir.join("kosong")).unwrap();
        let v = pindai_skills(std::slice::from_ref(&dir));
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].nama, "alfa");
        assert_eq!(v[0].deskripsi, "skill pertama");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn pindai_plugin_valid_json() {
        let dir = tmp("plugins");
        std::fs::create_dir_all(dir.join("cuaca")).unwrap();
        std::fs::write(
            dir.join("cuaca/plugin.json"),
            r#"{"name":"cuaca","description":"ramalan"}"#,
        )
        .unwrap();
        std::fs::create_dir_all(dir.join("rusak")).unwrap();
        std::fs::write(dir.join("rusak/plugin.json"), "{").unwrap();
        let v = pindai_plugin(&dir);
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].nama, "cuaca");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
