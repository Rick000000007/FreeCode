use freecode_ai::providers::{ProviderFactory, ProviderType};
use freecode_core::config::ProviderConfig;

#[test]
fn test_provider_type_from_str() {
    assert_eq!(ProviderType::from_str("anthropic"), Some(ProviderType::Anthropic));
    assert_eq!(ProviderType::from_str("openai"), Some(ProviderType::OpenAI));
    assert_eq!(ProviderType::from_str("ollama"), Some(ProviderType::Ollama));
    assert_eq!(ProviderType::from_str("unknown"), Some(ProviderType::Custom));
}

#[test]
fn test_provider_type_properties() {
    assert!(ProviderType::Anthropic.is_anthropic_format());
    assert!(ProviderType::OpenAI.is_openai_compatible());
    assert!(ProviderType::Ollama.is_local());
    assert!(ProviderType::LMStudio.is_local());
    assert!(!ProviderType::Anthropic.is_local());
}

#[tokio::test]
async fn test_ollama_provider_creation() {
    let config = ProviderConfig {
        name: "ollama".to_string(),
        api_key: None,
        base_url: Some("http://localhost:11434".to_string()),
        default_model: Some("qwen3:latest".to_string()),
        timeout_seconds: 60,
        extra_headers: Default::default(),
        extra_params: Default::default(),
    };

    let provider = ProviderFactory::create(ProviderType::Ollama, config);
    assert!(provider.is_ok());
    
    let client = provider.unwrap();
    assert_eq!(client.name(), "ollama");
    assert!(client.is_configured());
}

#[test]
fn test_builtin_tools() {
    let tools = freecode_ai::tools::BuiltInTools::all();
    assert!(!tools.is_empty());
    
    let tool_names: Vec<&str> = tools.iter().map(|t| t.name.as_str()).collect();
    assert!(tool_names.contains(&"read_file"));
    assert!(tool_names.contains(&"write_file"));
    assert!(tool_names.contains(&"edit_file"));
    assert!(tool_names.contains(&"search_files"));
    assert!(tool_names.contains(&"execute_command"));
}
