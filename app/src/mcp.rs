#![allow(dead_code)]
//! Klien MCP stdio minimal (JSON-RPC 2.0, satu pesan per baris).
//! Kontrak: `initialize` → `notifications/initialized` → `tools/list`.
//! Hanya discovery; pemanggilan tool tidak diekspos UI (butuh izin eksplisit
//! lewat Izin Dulu di masa depan).
//!
//! Konfigurasi: `%APPDATA%\Pitipiwpiw\mcp.json`
//! ```json
//! { "server": [ { "nama": "fs", "perintah": "npx", "args": ["-y", "@modelcontextprotocol/server-filesystem", "C:\\"] } ] }
//! ```
//! Proses anak dimatikan paksa setelah 10 detik supaya UI tidak menggantung.

use std::io::{BufRead, Write};
use std::process::{Command, Stdio};
use std::time::Duration;

use crate::prefs;

const BATAS_DETIK: u64 = 10;

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Server {
    pub nama: String,
    pub perintah: String,
    #[serde(default)]
    pub args: Vec<String>,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Konfig {
    #[serde(default)]
    pub server: Vec<Server>,
}

fn path_konfig() -> std::path::PathBuf {
    prefs::data_dir().join("mcp.json")
}

impl Konfig {
    pub fn load() -> Self {
        std::fs::read_to_string(path_konfig())
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn simpan(&self) -> Result<(), String> {
        let p = path_konfig();
        if let Some(dir) = p.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        let s = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        let tmp = p.with_extension("json.tmp");
        std::fs::write(&tmp, s).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, &p).map_err(|e| e.to_string())
    }
}

fn tulis(w: &mut impl Write, v: serde_json::Value) -> Result<(), String> {
    writeln!(w, "{v}").map_err(|e| format!("tulis MCP gagal: {e}"))
}

/// Baca baris sampai balasan dengan `id` yang diminta. Notifikasi/log server
/// (tanpa id atau id lain) dilewati. Batas baris mencegah server banjir output.
fn baca_id(r: &mut impl BufRead, id: u64) -> Result<serde_json::Value, String> {
    let mut baris = String::new();
    for _ in 0..200 {
        baris.clear();
        let n = r
            .read_line(&mut baris)
            .map_err(|e| format!("baca MCP gagal: {e}"))?;
        if n == 0 {
            return Err("server MCP menutup stdout".to_string());
        }
        let Ok(v) = serde_json::from_str::<serde_json::Value>(baris.trim()) else {
            continue;
        };
        if v.get("id").and_then(|x| x.as_u64()) == Some(id) {
            if let Some(err) = v.get("error") {
                return Err(format!("MCP error: {err}"));
            }
            return Ok(v);
        }
    }
    Err("tidak ada balasan MCP yang cocok".to_string())
}

/// Sesi penuh di atas dua stream. Dipisah dari proses supaya bisa diuji
/// dengan pipe in-memory tanpa melahirkan proses nyata.
pub fn jalan_sesi(
    masuk: &mut impl BufRead,
    keluar: &mut impl Write,
) -> Result<Vec<String>, String> {
    tulis(
        keluar,
        serde_json::json!({
            "jsonrpc": "2.0", "id": 1, "method": "initialize",
            "params": {
                "protocolVersion": "2024-11-05",
                "capabilities": {},
                "clientInfo": { "name": "pitipiwpiw", "version": "0.1.5" }
            }
        }),
    )?;
    baca_id(masuk, 1)?;
    tulis(
        keluar,
        serde_json::json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }),
    )?;
    tulis(
        keluar,
        serde_json::json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list", "params": {} }),
    )?;
    let v = baca_id(masuk, 2)?;
    let tools = v
        .get("result")
        .and_then(|r| r.get("tools"))
        .and_then(|t| t.as_array())
        .ok_or_else(|| "balasan tools/list tanpa array tools".to_string())?;
    Ok(tools
        .iter()
        .filter_map(|t| t.get("name").and_then(|n| n.as_str()))
        .map(str::to_string)
        .collect())
}

/// Jalankan satu server, minta daftar tool, lalu matikan prosesnya.
pub fn uji(server: &Server) -> Result<Vec<String>, String> {
    if server.perintah.trim().is_empty() {
        return Err("perintah kosong".to_string());
    }
    let mut child = Command::new(&server.perintah)
        .args(&server.args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("gagal menjalankan `{}`: {e}", server.perintah))?;

    // Watchdog: proses MCP yang tidak menjawab tidak boleh menahan UI.
    let pid = child.id();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(BATAS_DETIK));
        let _ = Command::new("taskkill")
            .args(["/PID", &pid.to_string(), "/F", "/T"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    });

    let mut masuk = std::io::BufReader::new(
        child
            .stdout
            .take()
            .ok_or_else(|| "stdout MCP tidak tersedia".to_string())?,
    );
    let mut keluar = child
        .stdin
        .take()
        .ok_or_else(|| "stdin MCP tidak tersedia".to_string())?;

    let hasil = jalan_sesi(&mut masuk, &mut keluar);
    let _ = child.kill();
    let _ = child.wait();
    hasil
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn sesi_mcp_meminta_tools_dan_mengabaikan_notifikasi() {
        let balasan = concat!(
            "{\"jsonrpc\":\"2.0\",\"method\":\"notifications/message\",\"params\":{}}\n",
            "{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{\"protocolVersion\":\"2024-11-05\"}}\n",
            "{\"jsonrpc\":\"2.0\",\"id\":2,\"result\":{\"tools\":[{\"name\":\"cari\"},{\"name\":\"buka\"}]}}\n"
        );
        let mut masuk = Cursor::new(balasan.as_bytes());
        let mut keluar = Vec::new();
        let tools = jalan_sesi(&mut masuk, &mut keluar).unwrap();
        assert_eq!(tools, vec!["cari", "buka"]);
        let tertulis = String::from_utf8(keluar).unwrap();
        assert!(tertulis.contains("initialize"));
        assert!(tertulis.contains("notifications/initialized"));
        assert!(tertulis.contains("tools/list"));
    }

    #[test]
    fn error_jsonrpc_diteruskan() {
        let balasan =
            "{\"jsonrpc\":\"2.0\",\"id\":1,\"error\":{\"code\":-32601,\"message\":\"nope\"}}\n";
        let mut masuk = Cursor::new(balasan.as_bytes());
        let mut keluar = Vec::new();
        let e = jalan_sesi(&mut masuk, &mut keluar).unwrap_err();
        assert!(e.contains("nope"));
    }

    #[test]
    fn konfig_roundtrip() {
        let dir = std::env::temp_dir().join(format!("pitipiwpiw-mcp-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        // Path dihitung dari PITIPIWPIW_DATA_DIR; jangan ganggu env global test lain.
        let p = dir.join("mcp.json");
        let k = Konfig {
            server: vec![Server {
                nama: "fs".into(),
                perintah: "npx".into(),
                args: vec!["-y".into(), "server-fs".into()],
            }],
        };
        std::fs::write(&p, serde_json::to_string(&k).unwrap()).unwrap();
        let balik: Konfig = serde_json::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap();
        assert_eq!(balik.server[0].nama, "fs");
        assert_eq!(balik.server[0].args.len(), 2);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
