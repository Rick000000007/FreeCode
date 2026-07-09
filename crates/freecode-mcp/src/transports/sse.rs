use super::Transport;
use freecode_core::{FreeCodeError, Result};
use reqwest::header::{HeaderMap, HeaderValue, CONTENT_TYPE};
use std::collections::HashMap;
use tracing::{debug, error, info, warn};

/// SSE (Server-Sent Events) transport for MCP servers
pub struct SseTransport {
    url: String,
    client: reqwest::Client,
    headers: HeaderMap,
    connected: bool,
}

impl SseTransport {
    pub fn new(url: impl Into<String>) -> Self {
        let url = url.into();
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(60))
            .build()
            .unwrap_or_default();

        let mut headers = HeaderMap::new();
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("text/event-stream"));

        Self {
            url,
            client,
            headers,
            connected: false,
        }
    }

    pub fn with_headers(mut self, headers: HashMap<String, String>) -> Self {
        for (key, value) in headers {
            if let Ok(name) = reqwest::header::HeaderName::from_bytes(key.as_bytes()) {
                if let Ok(val) = HeaderValue::from_str(&value) {
                    self.headers.insert(name, val);
                }
            }
        }
        self
    }

    pub fn with_timeout(mut self, seconds: u64) -> Self {
        self.client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(seconds))
            .build()
            .unwrap_or_default();
        self
    }

    /// Connect to the SSE endpoint
    pub async fn connect(&mut self) -> Result<()> {
        info!("Connecting to SSE endpoint: {}", self.url);

        let response = self
            .client
            .get(&self.url)
            .headers(self.headers.clone())
            .send()
            .await
            .map_err(|e| FreeCodeError::Mcp(format!("Failed to connect to SSE: {}", e)))?;

        if !response.status().is_success() {
            return Err(FreeCodeError::Mcp(format!(
                "SSE connection failed: HTTP {}",
                response.status()
            )));
        }

        self.connected = true;
        info!("SSE connection established to {}", self.url);
        Ok(())
    }
}

#[async_trait::async_trait]
impl Transport for SseTransport {
    async fn send(&mut self, message: &str) -> Result<String> {
        if !self.connected {
            self.connect().await?;
        }

        // For SSE-based MCP, we typically POST to a message endpoint
        let message_url = format!("{}/message", self.url.trim_end_matches('/'));

        let response = self
            .client
            .post(&message_url)
            .headers(self.headers.clone())
            .body(message.to_string())
            .send()
            .await
            .map_err(|e| FreeCodeError::Mcp(format!("Failed to send message: {}", e)))?;

        let status = response.status();
        let body = response
            .text()
            .await
            .unwrap_or_default();

        if !status.is_success() {
            return Err(FreeCodeError::Mcp(format!(
                "HTTP {}: {}",
                status, body
            )));
        }

        debug!("SSE response: {}", body);
        Ok(body)
    }

    fn is_connected(&self) -> bool {
        self.connected
    }

    async fn close(&mut self) -> Result<()> {
        self.connected = false;
        info!("SSE connection closed");
        Ok(())
    }
}
