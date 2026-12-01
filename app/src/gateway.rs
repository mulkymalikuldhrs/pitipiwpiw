//! Client REST ke Pintu Pipipiw (si inti). Kontrak: docs/specs.md.
//! UI tidak pernah depend crate inti — tipe di-mirror di sini (ADR 0001).
//!
//! Skeleton fase D: beberapa endpoint belum dipakai UI. dead_code di-allow
//! sampai tab/tab-set berikutnya memakainya.
#![allow(dead_code)]

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HealthStatus {
    Healthy,
    Degraded,
    Unhealthy,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthResponse {
    pub status: HealthStatus,
    pub version: String,
    pub uptime_seconds: u64,
    #[serde(default)]
    pub components: std::collections::HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Agent {
    pub id: String,
    pub name: String,
    pub status: String,
    #[serde(default)]
    pub last_heartbeat: Option<String>,
    #[serde(default)]
    pub memory_usage_mb: Option<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentsResponse {
    pub agents: Vec<Agent>,
}

/// Error keputusan approval (kontrak specs.md §6.2a). 409 bukan error
/// mentah — dipetakan ke persona, bukan teks HTTP.
#[derive(Debug, Clone, PartialEq)]
pub enum DecisionError {
    SudahDiputuskan, // 409, approval sudah decided
    TempoHabis,      // 409, expires_at lewat
    Lain(String),    // 409 lainnya / body tak dikenal
}

impl DecisionError {
    /// Pesan persona untuk popup (design.md §5.7 state error).
    pub fn pesan(&self) -> String {
        match self {
            Self::SudahDiputuskan => "izin ini sudah diputuskan".to_string(),
            Self::TempoHabis => "tempohnya habis".to_string(),
            Self::Lain(msg) => format!("pintu menolak dengan wajah aneh: {msg}"),
        }
    }

    /// Approval masih layak ditampilkan ulang setelah gagal kirim. 409
    /// `SudahDiputuskan`/`TempoHabis` berarti status sudah final di server;
    /// `Lain` (jaringan/5xx/409 tak dikenal) boleh dicoba lagi.
    pub fn masih_berlaku(&self) -> bool {
        matches!(self, Self::Lain(_))
    }
}

impl From<reqwest::Error> for DecisionError {
    fn from(e: reqwest::Error) -> Self {
        Self::Lain(e.to_string())
    }
}

impl From<anyhow::Error> for DecisionError {
    fn from(e: anyhow::Error) -> Self {
        Self::Lain(e.to_string())
    }
}

/// `id` approval hanya boleh alnum/dash/underscore: id dari respons
/// Kandang masuk URL path — tanpa ini, `/` atau `..` = path injection.
pub(crate) fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// Parse HTTP 409 + body message → `DecisionError` (kontrak §6.2a).
/// Tanpa server: unit testable murni dari status + body JSON.
fn parse_409(body: &str) -> DecisionError {
    let msg = serde_json::from_str::<serde_json::Value>(body)
        .ok()
        .and_then(|v| {
            v.get("error")
                .and_then(|e| e.get("message"))
                .or_else(|| v.get("message"))
                .and_then(|m| m.as_str().map(str::to_string))
        })
        .unwrap_or_default();
    let lower = msg.to_lowercase();
    if lower.contains("sudah") || lower.contains("already") || lower.contains("decided") {
        DecisionError::SudahDiputuskan
    } else if lower.contains("tempo") || lower.contains("expired") || lower.contains("ttl") {
        DecisionError::TempoHabis
    } else {
        DecisionError::Lain(if msg.is_empty() {
            body.to_string()
        } else {
            msg
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoredEntry {
    pub id: String,
    pub score: f32,
    pub content: String,
    #[serde(default)]
    pub metadata: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemorySearchResponse {
    pub results: Vec<ScoredEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryStatsResponse {
    pub total_entries: u64,
    pub vector_dim: usize,
    #[serde(default)]
    pub hybrid_config: serde_json::Value,
    #[serde(default)]
    pub index_size_mb: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolResult {
    #[serde(default)]
    pub result: serde_json::Value,
}

pub struct GatewayClient {
    base_url: String,
    http: reqwest::Client,
}

/// Identitas pemanggil untuk audit (ADR 0002 §3.1). Tanpa header ini,
/// server mencatat aksi sebagai `human:local` — jejak audit kabur.
/// Kontrak, bukan konvensi: semua client UI wajib menyetel header ini.
pub const ACTOR_HEADER: &str = "x-duct-actor";
pub const ACTOR_OWNER: &str = "human:owner";

/// Tolak origin non-loopback (fail-closed, ADR 0002 §3.3). Satu sumber
/// untuk semua klien: server sudah menolak, klien jangan pernah mengirim
/// token ke host lain.
fn assert_loopback_url(base_url: &str) -> Result<()> {
    // reqwest::Url = parser RFC 3986: menutup bypass userinfo bracket
    // (http://[::1]@evil.com — host asli = evil.com) dan normalisasi
    // uppercase (LOCALHOST). Userinfo apa pun ditolak mentah.
    let u = reqwest::Url::parse(base_url)?;
    anyhow::ensure!(
        u.username().is_empty() && u.password().is_none(),
        "userinfo di URL ditolak"
    );
    anyhow::ensure!(
        matches!(u.scheme(), "http" | "https"),
        "scheme harus http/https"
    );
    // host_str() mengembalikan "[::1]" untuk IPv6 — bandingkan setelah
    // bracket dilepas, lalu IP apa pun yang loopback (127.0.0.0/8, ::1)
    // diterima; nama domain harus persis "localhost".
    let host = u.host_str().unwrap_or_default();
    let ip = host
        .trim_start_matches('[')
        .trim_end_matches(']')
        .parse::<std::net::IpAddr>();
    let ok = host == "localhost" || ip.map(|a| a.is_loopback()).unwrap_or(false);
    anyhow::ensure!(ok, "origin non-loopback ditolak: {host}");
    Ok(())
}

/// Nama tool = satu segmen path (`/tools/{name}/invoke`). `..`, `/`, `?`, `#`
/// bisa menggeser endpoint; allowlist sempit menutupnya sejak awal.
fn is_valid_tool_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && !name.contains("..")
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.' | ':'))
}

impl GatewayClient {
    pub fn new(base_url: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into().trim_end_matches('/').to_string(),
            http: reqwest::Client::builder()
                .connect_timeout(Duration::from_secs(2))
                .timeout(Duration::from_secs(5))
                .build()
                .expect("reqwest client"),
        }
    }

    fn url(&self, path: &str) -> String {
        format!("{}/api/v1{path}", self.base_url)
    }

    /// Sama seperti KandangClient: origin non-loopback ditolak sebelum
    /// request dibangun (fail-closed, ADR 0002 §3.3).
    fn assert_loopback(&self) -> Result<()> {
        assert_loopback_url(&self.base_url)
    }

    /// Semua request keluar lewat sini supaya header aktor tidak pernah
    /// lupa dipasang (satu lubang, satu saringan) dan guard origin tidak
    /// bisa terlewat.
    fn req(&self, method: reqwest::Method, path: &str) -> Result<reqwest::RequestBuilder> {
        self.assert_loopback()?;
        Ok(self
            .http
            .request(method, self.url(path))
            .header(ACTOR_HEADER, ACTOR_OWNER))
    }

    async fn get_json<T: for<'de> Deserialize<'de>>(&self, path: &str) -> Result<T> {
        let resp = self.req(reqwest::Method::GET, path)?.send().await?;
        if !resp.status().is_success() {
            anyhow::bail!("GET {path} -> HTTP {}", resp.status());
        }
        Ok(resp.json().await?)
    }

    pub async fn health(&self) -> Result<HealthResponse> {
        self.get_json("/health").await
    }

    pub async fn agents(&self) -> Result<Vec<Agent>> {
        let r: AgentsResponse = self.get_json("/agents").await?;
        Ok(r.agents)
    }

    pub async fn memory_stats(&self) -> Result<MemoryStatsResponse> {
        self.get_json("/memory/stats").await
    }

    pub async fn memory_search(
        &self,
        query: &str,
        top_k: usize,
        blend: f32,
    ) -> Result<Vec<ScoredEntry>> {
        let body = serde_json::json!({ "query": query, "top_k": top_k, "blend": blend });
        let resp = self
            .req(reqwest::Method::POST, "/memory/search")?
            .json(&body)
            .send()
            .await?;
        if !resp.status().is_success() {
            anyhow::bail!("POST /memory/search -> HTTP {}", resp.status());
        }
        let r: MemorySearchResponse = resp.json().await?;
        Ok(r.results)
    }

    pub async fn invoke_tool(&self, name: &str, params: serde_json::Value) -> Result<ToolResult> {
        anyhow::ensure!(is_valid_tool_name(name), "nama tool tak valid: {name}");
        let path = format!("/tools/{name}/invoke");
        let body = serde_json::json!({ "params": params });
        let resp = self
            .req(reqwest::Method::POST, &path)?
            .json(&body)
            .send()
            .await?;
        if !resp.status().is_success() {
            anyhow::bail!("POST /tools/{name}/invoke -> HTTP {}", resp.status());
        }
        Ok(resp.json().await?)
    }

    pub async fn reload_config(&self) -> Result<()> {
        let resp = self
            .req(reqwest::Method::POST, "/config/reload")?
            .send()
            .await?;
        if !resp.status().is_success() {
            anyhow::bail!("POST /config/reload -> HTTP {}", resp.status());
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// KandangClient — kontrol misi/policy/audit (ADR 0002 §2, :7420)
// ---------------------------------------------------------------------------

/// Client ke Kandang. Kontrak ADR 0002 §3.2:
/// - Semua endpoint `/api/*` butuh `Authorization: Bearer $KANDANG_HUB_TOKEN`,
///   KECUALI `/api/health` (dipakai Cek Napas, tidak bocorkan data).
/// - Token dari env, tidak pernah ditulis ke file atau log.
pub struct KandangClient {
    base_url: String,
    token: Option<String>,
    http: reqwest::Client,
}

impl KandangClient {
    /// Token dibaca dari env `KANDANG_HUB_TOKEN` sekali di sini. Hilang =
    /// client tetap bisa `health()` saja (Cek Napas) — selebihnya gagal jelas.
    pub fn new(base_url: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into().trim_end_matches('/').to_string(),
            token: std::env::var("KANDANG_HUB_TOKEN").ok(),
            http: reqwest::Client::builder()
                .connect_timeout(Duration::from_secs(2))
                .timeout(Duration::from_secs(5))
                .build()
                .expect("reqwest client"),
        }
    }

    /// Tolak origin non-loopback di sisi KLIEN juga (fail-closed, ADR 0002
    /// §3.3): server sudah menolak, tapi klien jangan sampai mengirim ke
    /// host yang bukan 127.0.0.1/::1/localhost.
    fn assert_loopback(&self) -> Result<()> {
        // reqwest::Url = parser RFC 3986: menutup bypass userinfo bracket
        // (http://[::1]@evil.com — host asli = evil.com) dan normalisasi
        // uppercase (LOCALHOST). Userinfo apa pun ditolak mentah.
        let u = reqwest::Url::parse(&self.base_url)?;
        anyhow::ensure!(
            u.username().is_empty() && u.password().is_none(),
            "userinfo di URL ditolak"
        );
        anyhow::ensure!(
            matches!(u.scheme(), "http" | "https"),
            "scheme harus http/https"
        );
        // host_str() mengembalikan "[::1]" untuk IPv6 — bandingkan setelah
        // bracket dilepas, lalu IP apa pun yang loopback (127.0.0.0/8, ::1)
        // diterima; nama domain harus persis "localhost".
        let host = u.host_str().unwrap_or_default();
        let ip = host
            .trim_start_matches('[')
            .trim_end_matches(']')
            .parse::<std::net::IpAddr>();
        let ok = host == "localhost" || ip.map(|a| a.is_loopback()).unwrap_or(false);
        anyhow::ensure!(ok, "origin non-loopback ditolak: {host}");
        Ok(())
    }

    fn url(&self, path: &str) -> String {
        format!("{base_url}{path}", base_url = self.base_url)
    }

    /// Request dengan Bearer + header aktor. Path di sini HARUS mulai `/api`.
    fn req(&self, method: reqwest::Method, path: &str) -> Result<reqwest::RequestBuilder> {
        self.assert_loopback()?;
        let mut b = self
            .http
            .request(method, self.url(path))
            .header(ACTOR_HEADER, ACTOR_OWNER);
        if let Some(tok) = &self.token {
            b = b.bearer_auth(tok);
        }
        Ok(b)
    }

    /// Cek Napas: satu-satunya endpoint bebas token (ADR 0002 §3.2).
    pub async fn health(&self) -> Result<bool> {
        self.assert_loopback()?;
        let resp = self.http.get(self.url("/api/health")).send().await?;
        Ok(resp.status().is_success())
    }

    /// Daftar approval pending — sumber tampilan Izin Dulu (ADR 0004 §3.2).
    pub async fn approvals_pending(&self) -> Result<serde_json::Value> {
        let resp = self
            .req(reqwest::Method::GET, "/api/approvals?status=pending")?
            .send()
            .await?;
        if !resp.status().is_success() {
            anyhow::bail!("GET /api/approvals -> HTTP {}", resp.status());
        }
        Ok(resp.json().await?)
    }

    /// Tombol `Boleh` (ADR 0002 §5). 409 → `DecisionError` persona,
    /// bukan error mentah (kontrak specs.md §6.2a).
    pub async fn approve(&self, id: &str) -> std::result::Result<(), DecisionError> {
        if !is_valid_id(id) {
            return Err(DecisionError::Lain("id tak valid".into()));
        }
        let path = format!("/api/approvals/{id}/approve");
        let resp = self.req(reqwest::Method::POST, &path)?.send().await?;
        if resp.status() == reqwest::StatusCode::CONFLICT {
            let body = resp.text().await.unwrap_or_default();
            return Err(parse_409(&body));
        }
        if !resp.status().is_success() {
            return Err(DecisionError::Lain(format!(
                "POST approvals/{id}/approve -> HTTP {}",
                resp.status()
            )));
        }
        Ok(())
    }

    /// Tombol `Jangan` dengan reason singkat dari pilihan user.
    pub async fn deny(&self, id: &str, reason: &str) -> std::result::Result<(), DecisionError> {
        if !is_valid_id(id) {
            return Err(DecisionError::Lain("id tak valid".into()));
        }
        let path = format!("/api/approvals/{id}/deny");
        let body = serde_json::json!({ "reason": reason });
        let resp = self
            .req(reqwest::Method::POST, &path)?
            .json(&body)
            .send()
            .await?;
        if resp.status() == reqwest::StatusCode::CONFLICT {
            let body = resp.text().await.unwrap_or_default();
            return Err(parse_409(&body));
        }
        if !resp.status().is_success() {
            return Err(DecisionError::Lain(format!(
                "POST approvals/{id}/deny -> HTTP {}",
                resp.status()
            )));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loopback_diterima() {
        for base in [
            "http://127.0.0.1:7420",
            "http://localhost:7420",
            "http://[::1]:7420",
        ] {
            let c = KandangClient::new(base);
            assert!(c.assert_loopback().is_ok(), "{base} harus diterima");
        }
    }

    #[test]
    fn bypass_userinfo_dan_scheme_ditolak() {
        // AuditSecurity: bracket userinfo menyembunyikan host asli.
        for base in [
            "http://[::1]@evil.com:7420",
            "http://user:pass@127.0.0.1:7420",
            "ftp://127.0.0.1:7420",
            "http://127.0.0.1.evil.com:7420",
        ] {
            let c = KandangClient::new(base);
            assert!(c.assert_loopback().is_err(), "{base} harus ditolak");
        }
    }

    #[test]
    fn host_uppercase_ternormalisasi_loopback() {
        // url crate men-lowercase host: LOCALHOST = localhost = loopback.
        let c = KandangClient::new("http://LOCALHOST:7420");
        assert!(c.assert_loopback().is_ok());
    }

    #[test]
    fn nama_tool_satu_segmen_saja() {
        for ok in ["memory_search", "memory.search", "a-b_c:d", "x"] {
            assert!(is_valid_tool_name(ok), "{ok} harus valid");
        }
        for bad in [
            "",
            "../config/reload",
            "a/b",
            "x?y",
            "x#y",
            "tool name",
            "a..b",
        ] {
            assert!(!is_valid_tool_name(bad), "{bad} harus ditolak");
        }
    }

    #[test]
    fn id_tak_valid_ditolak() {
        // AuditSecurity: id dari JSON respons masuk URL path.
        assert!(is_valid_id("abc-123_X"));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("../secret"));
        assert!(!is_valid_id("a/b"));
        assert!(!is_valid_id("a b"));
        assert!(!is_valid_id("id?x=1"));
    }

    #[test]
    fn origin_non_loopback_ditolak() {
        for base in [
            "http://192.168.1.10:7420",
            "http://kandang.local:7420",
            "http://10.0.0.5:7420",
        ] {
            let c = KandangClient::new(base);
            assert!(c.assert_loopback().is_err(), "{base} harus ditolak");
        }
    }

    #[test]
    fn konstanta_aktor_sesuai_kontrak() {
        // Kalau ini berubah tanpa ADR baru, audit server jadi kabur.
        assert_eq!(ACTOR_HEADER, "x-duct-actor");
        assert_eq!(ACTOR_OWNER, "human:owner");
    }

    #[test]
    fn parse_409_petakan_persona() {
        // Kontrak specs.md §6.2a: 409 + body → persona, tanpa server.
        assert_eq!(
            parse_409(r#"{"error":{"code":"CONFLICT","message":"approval already decided"}}"#),
            DecisionError::SudahDiputuskan
        );
        assert_eq!(
            parse_409(r#"{"message":"izin ini sudah diputuskan"}"#),
            DecisionError::SudahDiputuskan
        );
        assert_eq!(
            parse_409(r#"{"error":{"message":"expires_at lewat, tempo habis"}}"#),
            DecisionError::TempoHabis
        );
        assert_eq!(
            parse_409(r#"{"message":"course changed mid-flight"}"#),
            DecisionError::Lain("course changed mid-flight".into())
        );
        assert_eq!(
            parse_409("body bukan json"),
            DecisionError::Lain("body bukan json".into())
        );
    }

    #[test]
    fn pesan_persona_tanpa_teks_http() {
        assert_eq!(
            DecisionError::SudahDiputuskan.pesan(),
            "izin ini sudah diputuskan"
        );
        assert_eq!(DecisionError::TempoHabis.pesan(), "tempohnya habis");
        assert!(!DecisionError::SudahDiputuskan.masih_berlaku());
        assert!(!DecisionError::TempoHabis.masih_berlaku());
        assert!(DecisionError::Lain("timeout".into()).masih_berlaku());
    }
}
