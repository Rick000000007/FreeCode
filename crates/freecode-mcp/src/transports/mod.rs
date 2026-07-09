pub mod stdio;
pub mod sse;

use freecode_core::Result;

/// Transport trait for MCP communication
#[async_trait::async_trait]
pub trait Transport: Send + Sync {
    /// Send a message and return the response
    async fn send(&mut self, message: &str) -> Result<String>;
    
    /// Check if transport is connected
    fn is_connected(&self) -> bool;
    
    /// Close the transport connection
    async fn close(&mut self) -> Result<()>;
}
