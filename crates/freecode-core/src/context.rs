use crate::types::{Message, MessageContent, MessageRole};
use serde::{Deserialize, Serialize};

/// Manages conversation context with compression and windowing
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextWindow {
    messages: Vec<Message>,
    max_tokens: usize,
    current_tokens: usize,
    compression_threshold: f64,
}

impl ContextWindow {
    pub fn new(max_tokens: usize) -> Self {
        Self {
            messages: Vec::new(),
            max_tokens,
            current_tokens: 0,
            compression_threshold: 0.8,
        }
    }

    pub fn add_message(&mut self, message: Message) {
        let tokens = self.estimate_tokens(&message);
        self.current_tokens += tokens;
        self.messages.push(message);
        self.maybe_compress();
    }

    pub fn get_messages(&self) -> &[Message] {
        &self.messages
    }

    pub fn get_messages_for_api(&self, max_count: Option<usize>) -> Vec<Message> {
        let count = max_count.unwrap_or(self.messages.len());
        self.messages.iter().rev().take(count).rev().cloned().collect()
    }

    pub fn clear(&mut self) {
        self.messages.clear();
        self.current_tokens = 0;
    }

    pub fn token_count(&self) -> usize {
        self.current_tokens
    }

    pub fn is_near_limit(&self) -> bool {
        self.current_tokens as f64 / self.max_tokens as f64 > self.compression_threshold
    }

    pub fn remaining_tokens(&self) -> usize {
        self.max_tokens.saturating_sub(self.current_tokens)
    }

    fn maybe_compress(&mut self) {
        if self.current_tokens > self.max_tokens {
            self.compress_oldest();
        }
    }

    fn compress_oldest(&mut self) {
        let system_msgs: Vec<_> = self
            .messages
            .iter()
            .enumerate()
            .filter(|(_, m)| m.role == MessageRole::System)
            .map(|(i, _)| i)
            .collect();

        let mut to_remove = Vec::new();
        let mut removed_tokens: usize = 0;
        let target = self.max_tokens * 3 / 4;

        for (idx, msg) in self.messages.iter().enumerate() {
            if system_msgs.contains(&idx) {
                continue;
            }
            if self.current_tokens - removed_tokens <= target {
                break;
            }
            let tokens = self.estimate_tokens(msg);
            to_remove.push(idx);
            removed_tokens += tokens;
        }

        for idx in to_remove.into_iter().rev() {
            self.messages.remove(idx);
        }
        self.current_tokens -= removed_tokens;
    }

    fn estimate_tokens(&self, message: &Message) -> usize {
        let text = match &message.content {
            MessageContent::Text(t) => t.as_str(),
            MessageContent::Parts(parts) => &parts
                .iter()
                .filter_map(|p| match p {
                    crate::types::ContentPart::Text { text } => Some(text.as_str()),
                    _ => None,
                })
                .collect::<Vec<_>>()
                .join(""),
        };
        // Rough estimate: ~4 characters per token on average
        (text.len() / 4).max(1)
    }

    /// Summarize old messages to save tokens
    pub fn summarize_history(&mut self, summary: String) {
        let summary_msg = Message {
            id: crate::types::MessageId(format!("summary-{}", chrono::Utc::now().timestamp())),
            role: MessageRole::System,
            content: MessageContent::Text(format!("Previous conversation summary: {}", summary)),
            timestamp: chrono::Utc::now(),
            metadata: Default::default(),
            model: None,
            usage: None,
        };

        // Remove all but the last few messages
        let keep_count = 4usize;
        let keep_start = self.messages.len().saturating_sub(keep_count);
        let recent: Vec<_> = self.messages.split_off(keep_start);

        self.current_tokens = self.estimate_tokens(&summary_msg);
        self.messages.clear();
        self.messages.push(summary_msg);

        for msg in recent {
            self.current_tokens += self.estimate_tokens(&msg);
            self.messages.push(msg);
        }
    }
}

/// Workspace context for repository-aware operations
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WorkspaceContext {
    pub project_type: Option<String>,
    pub language: Option<String>,
    pub framework: Option<String>,
    pub dependencies: Vec<String>,
    pub entry_points: Vec<String>,
    pub relevant_files: Vec<String>,
    pub git_status: Option<String>,
}

impl WorkspaceContext {
    pub fn to_system_prompt(&self) -> String {
        let mut parts = vec!["You are FreeCode, an expert coding assistant.".to_string()];

        if let Some(lang) = &self.language {
            parts.push(format!("The project is primarily written in {}.", lang));
        }
        if let Some(fw) = &self.framework {
            parts.push(format!("The framework is {}.", fw));
        }
        if !self.dependencies.is_empty() {
            parts.push(format!(
                "Key dependencies: {}",
                self.dependencies.join(", ")
            ));
        }
        if !self.entry_points.is_empty() {
            parts.push(format!(
                "Entry points: {}",
                self.entry_points.join(", ")
            ));
        }
        if let Some(git) = &self.git_status {
            parts.push(format!("Git status: {}", git));
        }

        parts.join("\n")
    }
}
