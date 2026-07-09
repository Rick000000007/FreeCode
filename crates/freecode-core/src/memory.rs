use crate::error::Result;
use crate::types::{Conversation, ConversationId};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

/// Persistent memory store for conversations and workspace data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryStore {
    conversations: HashMap<ConversationId, Conversation>,
    workspace_data: HashMap<String, serde_json::Value>,
    user_preferences: HashMap<String, String>,
    #[serde(skip)]
    storage_path: Option<PathBuf>,
}

impl Default for MemoryStore {
    fn default() -> Self {
        Self {
            conversations: HashMap::new(),
            workspace_data: HashMap::new(),
            user_preferences: HashMap::new(),
            storage_path: crate::config::FreeCodeConfig::data_dir().map(|d| d.join("memory.json")),
        }
    }
}

impl MemoryStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_path(path: PathBuf) -> Self {
        let mut store = Self::new();
        store.storage_path = Some(path);
        store
    }

    pub fn load() -> Result<Self> {
        let path = crate::config::FreeCodeConfig::data_dir()
            .map(|d| d.join("memory.json"))
            .ok_or_else(|| crate::error::FreeCodeError::Memory("Cannot determine data directory".to_string()))?;

        if path.exists() {
            let content = std::fs::read_to_string(&path)?;
            let mut store: MemoryStore = serde_json::from_str(&content)?;
            store.storage_path = Some(path);
            Ok(store)
        } else {
            Ok(MemoryStore::with_path(path))
        }
    }

    pub fn save(&self) -> Result<()> {
        if let Some(path) = &self.storage_path {
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let content = serde_json::to_string_pretty(self)?;
            std::fs::write(path, content)?;
        }
        Ok(())
    }

    pub fn get_conversation(&self, id: &ConversationId) -> Option<&Conversation> {
        self.conversations.get(id)
    }

    pub fn get_conversation_mut(&mut self, id: &ConversationId) -> Option<&mut Conversation> {
        self.conversations.get_mut(id)
    }

    pub fn store_conversation(&mut self, conversation: Conversation) {
        self.conversations.insert(conversation.id.clone(), conversation);
    }

    pub fn remove_conversation(&mut self, id: &ConversationId) -> Option<Conversation> {
        self.conversations.remove(id)
    }

    pub fn list_conversations(&self) -> Vec<&Conversation> {
        let mut convs: Vec<_> = self.conversations.values().collect();
        convs.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
        convs
    }

    pub fn get_workspace_data(&self, key: &str) -> Option<&serde_json::Value> {
        self.workspace_data.get(key)
    }

    pub fn set_workspace_data(&mut self, key: String, value: serde_json::Value) {
        self.workspace_data.insert(key, value);
    }

    pub fn get_preference(&self, key: &str) -> Option<&String> {
        self.user_preferences.get(key)
    }

    pub fn set_preference(&mut self, key: String, value: String) {
        self.user_preferences.insert(key, value);
    }

    pub fn clear_all(&mut self) {
        self.conversations.clear();
        self.workspace_data.clear();
        self.user_preferences.clear();
    }
}
