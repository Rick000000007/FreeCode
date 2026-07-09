use freecode_ai::client::AiClient;
use freecode_ai::providers::{ProviderFactory, ProviderType};
use freecode_core::config::FreeCodeConfig;
use freecode_core::context::WorkspaceContext;
use freecode_core::memory::MemoryStore;
use freecode_core::types::*;
use freecode_core::{FreeCodeError, Result};
use freecode_repo::analyzer::RepoAnalyzer;
use freecode_tools::executor::ToolRegistry;
use freecode_tools::file_ops::FileOps;
use freecode_tools::shell::ShellExecutor;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{debug, info, warn};

/// Main application state
pub struct App {
    pub config: FreeCodeConfig,
    pub client: Option<Arc<dyn AiClient>>,
    pub tool_registry: Arc<ToolRegistry>,
    pub file_ops: FileOps,
    pub shell: ShellExecutor,
    pub memory: RwLock<MemoryStore>,
    pub workspace_context: Option<WorkspaceContext>,
    pub conversation: RwLock<Conversation>,
    pub current_provider: String,
    pub current_model: String,
}

impl App {
    /// Create a new App instance
    pub async fn new(config: FreeCodeConfig) -> Result<Self> {
        info!("Initializing FreeCode app");

        // Initialize directories
        FreeCodeConfig::ensure_directories()?;

        // Initialize memory store
        let memory = match MemoryStore::load() {
            Ok(m) => m,
            Err(e) => {
                warn!("Failed to load memory store: {}", e);
                MemoryStore::new()
            }
        };

        // Initialize tool registry
        let tool_registry = Arc::new(ToolRegistry::new());

        // Initialize file operations
        let cwd = std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."));
        let file_ops = FileOps::new(&cwd);
        let shell = ShellExecutor::new(&cwd);

        // Detect workspace context
        let repo_analyzer = RepoAnalyzer::new(&cwd);
        let workspace_context = Some(repo_analyzer.detect_workspace());

        // Create conversation
        let conversation_id = ConversationId(freecode_core::utils::generate_id());
        let conversation = Conversation::new(conversation_id);

        let mut app = Self {
            current_provider: config.default_provider.clone(),
            current_model: config
                .default_provider_config()?
                .default_model
                .clone()
                .unwrap_or_default(),
            config,
            client: None,
            tool_registry,
            file_ops,
            shell,
            memory: RwLock::new(memory),
            workspace_context,
            conversation: RwLock::new(conversation),
        };

        // Initialize AI client
        if let Err(e) = app.init_client().await {
            warn!("Failed to initialize AI client: {}", e);
        }

        info!("FreeCode app initialized");
        Ok(app)
    }

    /// Initialize the AI client
    pub async fn init_client(&mut self) -> Result<()> {
        let provider_config = self.config.default_provider_config()?;
        let provider_type = ProviderType::from_str(&self.config.default_provider)
            .unwrap_or(ProviderType::Anthropic);

        info!(
            "Initializing AI client: provider={}, model={:?}",
            self.config.default_provider,
            provider_config.default_model
        );

        let client = ProviderFactory::create(provider_type, provider_config)?;

        // Health check
        if let Ok(healthy) = client.health_check().await {
            if !healthy {
                warn!("AI provider health check failed");
            } else {
                info!("AI provider is healthy");
            }
        }

        self.client = Some(client);
        Ok(())
    }

    /// Switch to a different provider
    pub async fn switch_provider(&mut self, provider_name: &str) -> Result<()> {
        info!("Switching to provider: {}", provider_name);

        let provider_config = self.config.get_provider(provider_name)?;
        let provider_type = ProviderType::from_str(provider_name)
            .ok_or_else(|| FreeCodeError::Config(format!("Unknown provider: {}", provider_name)))?;

        let client = ProviderFactory::create(provider_type, provider_config)?;
        self.client = Some(client);
        self.current_provider = provider_name.to_string();

        info!("Switched to provider: {}", provider_name);
        Ok(())
    }

    /// Switch to a different model
    pub async fn switch_model(&mut self, model: &str) -> Result<()> {
        info!("Switching to model: {}", model);

        // Parse model reference (can be "provider/model" or just "model")
        let (provider, model_name) = freecode_core::utils::parse_model_ref(model, &self.current_provider);

        if provider != self.current_provider {
            self.switch_provider(&provider).await?;
        }

        if let Some(client) = self.client.as_mut() {
            // We need to cast to modify - in practice we'd use a different pattern
            // For now, just update the config
            self.current_model = model_name.clone();
            if let Some(provider) = self.config.providers.get_mut(&self.current_provider) {
                provider.default_model = Some(model_name);
            }
        }

        info!("Switched to model: {}", model);
        Ok(())
    }

    /// Get the current AI client
    pub fn client(&self) -> Result<Arc<dyn AiClient>> {
        self.client
            .clone()
            .ok_or_else(|| FreeCodeError::AiProvider {
                provider: self.current_provider.clone(),
                message: "No AI client configured".to_string(),
            })
    }

    /// Send a message and get a response (non-streaming)
    pub async fn send_message(&self, message: &str) -> Result<CompletionResponse> {
        let client = self.client()?;

        let mut conversation = self.conversation.write().await;

        // Add user message
        let user_msg = Message {
            id: MessageId(freecode_core::utils::generate_short_id()),
            role: MessageRole::User,
            content: MessageContent::Text(message.to_string()),
            timestamp: chrono::Utc::now(),
            metadata: Default::default(),
            model: None,
            usage: None,
        };
        conversation.add_message(user_msg);

        // Build completion options
        let workspace_ctx = self.workspace_context.as_ref().map(|ctx| ctx.to_system_prompt());

        let tools = if self.config.features.agent_mode {
            Some(freecode_ai::tools::BuiltInTools::all())
        } else {
            None
        };

        let options = freecode_ai::client::CompletionOptions {
            model: self.current_model.clone(),
            messages: conversation.messages.clone(),
            tools,
            system_prompt: workspace_ctx,
            stream: false,
            temperature: Some(0.7),
            max_tokens: Some(4096),
            ..Default::default()
        };

        // Get response
        let response = client.complete(options).await?;

        // Add assistant message
        let assistant_content = if response.tool_calls.is_empty() {
            MessageContent::Text(response.content.clone())
        } else {
            let mut parts = vec![ContentPart::Text {
                text: response.content.clone(),
            }];
            for tc in &response.tool_calls {
                parts.push(ContentPart::ToolUse {
                    id: tc.id.clone(),
                    name: tc.name.clone(),
                    input: tc.arguments.clone(),
                });
            }
            MessageContent::Parts(parts)
        };

        conversation.add_message(Message {
            id: MessageId(freecode_core::utils::generate_short_id()),
            role: MessageRole::Assistant,
            content: assistant_content,
            timestamp: chrono::Utc::now(),
            metadata: Default::default(),
            model: Some(self.current_model.clone()),
            usage: response.usage.clone(),
        });

        // Save conversation to memory
        {
            let memory = self.memory.read().await;
            let _ = memory.save();
        }

        Ok(response)
    }

    /// Get workspace context as a string
    pub fn workspace_context_string(&self) -> Option<String> {
        self.workspace_context.as_ref().map(|ctx| ctx.to_system_prompt())
    }

    /// Save the current conversation
    pub async fn save_conversation(&self, path: Option<&std::path::Path>) -> Result<()> {
        let conversation = self.conversation.read().await;
        let path = path
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| {
                FreeCodeConfig::data_dir()
                    .map(|d| d.join("conversations").join(format!("{}.json", conversation.id.0)))
                    .unwrap_or_else(|| std::path::PathBuf::from(format!("conversation-{}.json", conversation.id.0)))
            });

        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let content = serde_json::to_string_pretty(&*conversation)?;
        std::fs::write(&path, content)?;

        info!("Conversation saved to {:?}", path);
        Ok(())
    }

    /// Clear the current conversation
    pub async fn clear_conversation(&self) {
        let mut conversation = self.conversation.write().await;
        let new_id = ConversationId(freecode_core::utils::generate_id());
        *conversation = Conversation::new(new_id);
        info!("Conversation cleared");
    }
}

use freecode_ai::client::CompletionResponse;
use freecode_core::config::FreeCodeConfig;
