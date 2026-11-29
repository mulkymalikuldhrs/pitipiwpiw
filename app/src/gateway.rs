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

impl GatewayClient {
    pub fn new(base_url: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into().trim_end_matches('/').to_string(),
            http: reqwest::Client::builder()
                .timeout(Duration::from_secs(5))
                .build()
                .expect("reqwest client"),
        }
    }

    fn url(&self, path: &str) -> String {
        format!("{}/api/v1{path}", self.base_url)
    }

    /// Semua request keluar lewat sini supaya header aktor tidak pernah
    /// lupa dipasang (satu lubang, satu saringan).
    fn req(&self, method: reqwest::Method, path: &str) -> reqwest::RequestBuilder {
        self.http
            .request(method, self.url(path))
            .header(ACTOR_HEADER, ACTOR_OWNER)
    }

    async fn get_json<T: for<'de> Deserialize<'de>>(&self, path: &str) -> Result<T> {
        let resp = self.req(reqwest::Method::GET, path).send().await?;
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
            .req(reqwest::Method::POST, "/memory/search")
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
        let path = format!("/tools/{name}/invoke");
        let body = serde_json::json!({ "params": params });
        let resp = self
            .req(reqwest::Method::POST, &path)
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
            .req(reqwest::Method::POST, "/config/reload")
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
                .timeout(Duration::from_secs(5))
                .build()
                .expect("reqwest client"),
        }
    }

    /// Tolak origin non-loopback di sisi KLIEN juga (fail-closed, ADR 0002
    /// §3.3): server sudah menolak, tapi klien jangan sampai mengirim ke
    /// host yang bukan 127.0.0.1/::1/localhost.
    fn assert_loopback(&self) -> Result<()> {
        let after_scheme = self
            .base_url
            .trim_start_matches("http://")
            .trim_start_matches("https://");
        // IPv6 literal dalam bracket: http://[::1]:7420
        let host = if let Some(rest) = after_scheme.strip_prefix('[') {
            rest.split(']').next().unwrap_or("")
        } else {
            after_scheme.split(['/', ':']).next().unwrap_or("")
        };
        let ok = matches!(host, "127.0.0.1" | "::1" | "localhost");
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

    /// Tombol `Boleh` (ADR 0002 §5). 409 = bukan pending → caller tampilkan
    /// "sudah diputuskan/tempo habis", bukan error mentah.
    pub async fn approve(&self, id: &str) -> Result<serde_json::Value> {
        let path = format!("/api/approvals/{id}/approve");
        let resp = self.req(reqwest::Method::POST, &path)?.send().await?;
        if !resp.status().is_success() {
            anyhow::bail!("POST approvals/{id}/approve -> HTTP {}", resp.status());
        }
        Ok(resp.json().await?)
    }

    /// Tombol `Jangan` dengan reason singkat dari pilihan user.
    pub async fn deny(&self, id: &str, reason: &str) -> Result<serde_json::Value> {
        let path = format!("/api/approvals/{id}/deny");
        let body = serde_json::json!({ "reason": reason });
        let resp = self
            .req(reqwest::Method::POST, &path)?
            .json(&body)
            .send()
            .await?;
        if !resp.status().is_success() {
            anyhow::bail!("POST approvals/{id}/deny -> HTTP {}", resp.status());
        }
        Ok(resp.json().await?)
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
}
