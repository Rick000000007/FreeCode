use freecode_core::*;

#[test]
fn test_error_user_message() {
    let err = FreeCodeError::Authentication("invalid key".to_string());
    assert!(err.user_message().contains("Authentication"));
    assert!(err.is_retryable());

    let err = FreeCodeError::Interrupted;
    assert!(err.user_message().contains("cancelled"));
    assert!(err.is_interrupted());
}

#[test]
fn test_generate_id() {
    let id1 = utils::generate_id();
    let id2 = utils::generate_id();
    assert_ne!(id1, id2);
    assert!(!id1.is_empty());
}

#[test]
fn test_parse_model_ref() {
    assert_eq!(
        utils::parse_model_ref("openai/gpt-4", "anthropic"),
        ("openai".to_string(), "gpt-4".to_string())
    );
    assert_eq!(
        utils::parse_model_ref("gpt-4", "anthropic"),
        ("anthropic".to_string(), "gpt-4".to_string())
    );
}

#[test]
fn test_truncate() {
    assert_eq!(utils::truncate("hello", 10), "hello");
    assert_eq!(utils::truncate("hello world", 8), "hello...");
}

#[test]
fn test_format_bytes() {
    assert_eq!(utils::format_bytes(512), "512.0 B");
    assert_eq!(utils::format_bytes(1024), "1.0 KB");
    assert_eq!(utils::format_bytes(1024 * 1024), "1.0 MB");
}

#[test]
fn test_conversation() {
    let conv = types::Conversation::new(types::ConversationId("test".to_string()));
    assert_eq!(conv.messages.len(), 0);
    
    let msg = types::Message {
        id: types::MessageId("1".to_string()),
        role: types::MessageRole::User,
        content: types::MessageContent::Text("Hello".to_string()),
        timestamp: chrono::Utc::now(),
        metadata: Default::default(),
        model: None,
        usage: None,
    };
    
    let mut conv = conv;
    conv.add_message(msg);
    assert_eq!(conv.messages.len(), 1);
    assert!(conv.last_message().is_some());
}

#[test]
fn test_model_capabilities() {
    let caps = types::ModelCapabilities {
        streaming: true,
        tool_calling: true,
        ..Default::default()
    };
    assert!(caps.streaming);
    assert!(caps.tool_calling);
    assert!(!caps.vision);
}

#[test]
fn test_context_window() {
    use context::ContextWindow;
    
    let mut ctx = ContextWindow::new(1000);
    
    let msg = types::Message {
        id: types::MessageId("1".to_string()),
        role: types::MessageRole::User,
        content: types::MessageContent::Text("Hello world".to_string()),
        timestamp: chrono::Utc::now(),
        metadata: Default::default(),
        model: None,
        usage: None,
    };
    
    ctx.add_message(msg);
    assert_eq!(ctx.get_messages().len(), 1);
    assert!(!ctx.is_near_limit());
    assert!(ctx.remaining_tokens() > 0);
}

#[test]
fn test_workspace_context() {
    let ctx = context::WorkspaceContext {
        language: Some("rust".to_string()),
        framework: Some("cargo".to_string()),
        ..Default::default()
    };
    
    let prompt = ctx.to_system_prompt();
    assert!(prompt.contains("rust"));
    assert!(prompt.contains("cargo"));
}

#[test]
fn test_secret_masker() {
    use security::SecretMasker;
    
    let masker = SecretMasker::new();
    
    let text = "api_key=sk-1234567890abcdef";
    let masked = masker.mask(text);
    assert!(masked.contains("***"));
    
    let text = "Bearer abc123xyz789verylongtoken";
    let masked = masker.mask(text);
    assert!(masked.contains("***"));
}

#[test]
fn test_config_default() {
    let config = config::FreeCodeConfig::default();
    assert_eq!(config.default_provider, "anthropic");
    assert!(!config.providers.is_empty());
    assert!(config.features.agent_mode);
}

#[test]
fn test_config_serialization() {
    let config = config::FreeCodeConfig::default();
    let serialized = toml::to_string(&config).unwrap();
    let deserialized: config::FreeCodeConfig = toml::from_str(&serialized).unwrap();
    assert_eq!(config.default_provider, deserialized.default_provider);
}
