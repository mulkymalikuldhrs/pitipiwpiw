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

    async fn get_json<T: for<'de> Deserialize<'de>>(&self, path: &str) -> Result<T> {
        let resp = self.http.get(self.url(path)).send().await?;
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
            .http
            .post(self.url("/memory/search"))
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
        let resp = self.http.post(self.url(&path)).json(&body).send().await?;
        if !resp.status().is_success() {
            anyhow::bail!("POST /tools/{name}/invoke -> HTTP {}", resp.status());
        }
        Ok(resp.json().await?)
    }

    pub async fn reload_config(&self) -> Result<()> {
        let resp = self.http.post(self.url("/config/reload")).send().await?;
        if !resp.status().is_success() {
            anyhow::bail!("POST /config/reload -> HTTP {}", resp.status());
        }
        Ok(())
    }
}
