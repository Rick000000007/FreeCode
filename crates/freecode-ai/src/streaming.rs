use freecode_core::types::StreamChunk;
use freecode_core::Result;
use futures::stream::BoxStream;
use std::pin::Pin;
use std::task::{Context, Poll};

/// Handles AI streaming responses with buffering and processing
pub struct StreamHandler {
    buffer: String,
    accumulated: String,
    tool_call_buffer: String,
    in_tool_call: bool,
}

impl StreamHandler {
    pub fn new() -> Self {
        Self {
            buffer: String::new(),
            accumulated: String::new(),
            tool_call_buffer: String::new(),
            in_tool_call: false,
        }
    }

    /// Process a single chunk and return displayable output
    pub fn process_chunk(&mut self, chunk: &StreamChunk) -> String {
        self.accumulated.push_str(&chunk.delta);

        if !chunk.tool_calls.is_empty() {
            let mut result = chunk.delta.clone();
            for tc in &chunk.tool_calls {
                result.push_str(&format!(
                    "\n[Tool: {}({})]\n",
                    tc.name,
                    serde_json::to_string(&tc.arguments).unwrap_or_default()
                ));
            }
            result
        } else {
            chunk.delta.clone()
        }
    }

    /// Get all accumulated content
    pub fn accumulated(&self) -> &str {
        &self.accumulated
    }

    /// Get all accumulated content and clear buffer
    pub fn take_accumulated(&mut self) -> String {
        std::mem::take(&mut self.accumulated)
    }

    /// Reset the handler state
    pub fn reset(&mut self) {
        self.buffer.clear();
        self.accumulated.clear();
        self.tool_call_buffer.clear();
        self.in_tool_call = false;
    }

    /// Check if streaming has finished
    pub fn is_finished(&self, chunk: &StreamChunk) -> bool {
        chunk.finish_reason.is_some()
    }

    /// Get finish reason from chunk if present
    pub fn finish_reason(&self, chunk: &StreamChunk) -> Option<String> {
        chunk.finish_reason.map(|r| format!("{:?}", r))
    }
}

impl Default for StreamHandler {
    fn default() -> Self {
        Self::new()
    }
}

/// Trait for processing streams with custom behavior
#[async_trait::async_trait]
pub trait StreamProcessor: Send + Sync {
    async fn on_chunk(&mut self, chunk: &StreamChunk) -> Result<()>;
    async fn on_finish(&mut self, reason: Option<String>) -> Result<()>;
    async fn on_error(&mut self, error: &FreeCodeError) -> Result<()>;
}

use freecode_core::FreeCodeError;

/// Default stream processor that accumulates text
pub struct DefaultStreamProcessor {
    pub content: String,
    pub tool_calls: Vec<freecode_core::types::ToolCall>,
    pub token_usage: Option<freecode_core::types::TokenUsage>,
}

impl DefaultStreamProcessor {
    pub fn new() -> Self {
        Self {
            content: String::new(),
            tool_calls: Vec::new(),
            token_usage: None,
        }
    }
}

impl Default for DefaultStreamProcessor {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait::async_trait]
impl StreamProcessor for DefaultStreamProcessor {
    async fn on_chunk(&mut self, chunk: &StreamChunk) -> Result<()> {
        self.content.push_str(&chunk.delta);
        self.tool_calls.extend(chunk.tool_calls.clone());
        if chunk.usage.is_some() {
            self.token_usage = chunk.usage.clone();
        }
        Ok(())
    }

    async fn on_finish(&mut self, _reason: Option<String>) -> Result<()> {
        Ok(())
    }

    async fn on_error(&mut self, _error: &FreeCodeError) -> Result<()> {
        Ok(())
    }
}

/// Process a stream with a given processor
pub async fn process_stream(
    stream: &mut BoxStream<'static, Result<StreamChunk>>,
    processor: &mut dyn StreamProcessor,
) -> Result<()> {
    use futures::stream::StreamExt;

    while let Some(result) = stream.next().await {
        match result {
            Ok(chunk) => {
                processor.on_chunk(&chunk).await?;
                if chunk.finish_reason.is_some() {
                    processor.on_finish(chunk.finish_reason.map(|r| format!("{:?}", r))).await?;
                    break;
                }
            }
            Err(e) => {
                processor.on_error(&e).await?;
                return Err(e);
            }
        }
    }
    Ok(())
}
