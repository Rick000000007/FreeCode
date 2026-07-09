use crate::app::App;
use colored::Colorize;
use freecode_core::types::*;
use freecode_ui::components::Components;
use freecode_ui::MarkdownRenderer;
use futures::StreamExt;
use std::io::{self, Write};
use tracing::{debug, error, info};

/// Run interactive chat mode
pub async fn run_interactive(mut app: App, initial_message: Option<String>) -> freecode_core::Result<()> {
    println!("{}", Components::welcome_banner(env!("CARGO_PKG_VERSION")));
    println!("Type {} for available commands, {} to exit.\n", "/help".cyan(), "/exit".cyan());

    // Show current model
    println!("Model: {} ({})\n", 
        app.current_model.cyan(), 
        app.current_provider.yellow()
    );

    // Handle initial message if provided
    if let Some(msg) = initial_message {
        process_user_message(&mut app, &msg).await?;
    }

    let renderer = MarkdownRenderer::new();

    loop {
        print!("{} ", Components::prompt());
        io::stdout().flush().unwrap();

        let mut input = String::new();
        match io::stdin().read_line(&mut input) {
            Ok(_) => {},
            Err(e) => {
                eprintln!("Error reading input: {}", e);
                continue;
            }
        }

        let input = input.trim();
        if input.is_empty() {
            continue;
        }

        // Handle slash commands
        if input.starts_with('/') {
            match handle_slash_command(&mut app, input).await {
                Ok(should_exit) => {
                    if should_exit {
                        println!("{}", "Goodbye! 👋".bright_green());
                        break;
                    }
                }
                Err(e) => {
                    println!("{}", Components::error(&e.user_message()));
                }
            }
            continue;
        }

        // Process regular message
        if let Err(e) = process_user_message(&mut app, input).await {
            println!("{}", Components::error(&e.user_message()));
        }
    }

    Ok(())
}

/// Process a user message and display the response
async fn process_user_message(app: &mut App, message: &str) -> freecode_core::Result<()> {
    let client = app.client()?;
    let mut conversation = app.conversation.write().await;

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
    conversation.add_message(user_msg.clone());

    // Build workspace context
    let workspace_ctx = app.workspace_context.as_ref().map(|ctx| ctx.to_system_prompt());

    // Get available tools
    let tools = if app.config.features.agent_mode {
        Some(freecode_ai::tools::BuiltInTools::all())
    } else {
        None
    };

    // Build completion options
    let options = freecode_ai::client::CompletionOptions {
        model: app.current_model.clone(),
        messages: conversation.messages.clone(),
        tools: tools.clone(),
        system_prompt: workspace_ctx,
        stream: true,
        temperature: Some(0.7),
        max_tokens: Some(4096),
        ..Default::default()
    };

    // Display streaming response
    print!("\n{} ", "FreeCode".bright_cyan().bold());
    io::Write::flush(&mut std::io::stdout()).unwrap();

    match client.stream(options).await {
        Ok(mut stream) => {
            let mut full_response = String::new();
            let mut tool_calls = Vec::new();

            while let Some(chunk_result) = stream.next().await {
                match chunk_result {
                    Ok(chunk) => {
                        // Print streaming content
                        if !chunk.delta.is_empty() {
                            print!("{}", chunk.delta);
                            full_response.push_str(&chunk.delta);
                            io::Write::flush(&mut std::io::stdout()).unwrap();
                        }

                        // Collect tool calls
                        for tc in &chunk.tool_calls {
                            tool_calls.push(tc.clone());
                        }

                        // Check if finished
                        if chunk.finish_reason.is_some() {
                            println!();
                            break;
                        }
                    }
                    Err(e) => {
                        println!("\n{}", Components::error(&format!("Stream error: {}", e)));
                        break;
                    }
                }
            }

            // Execute tool calls if any
            if !tool_calls.is_empty() {
                println!("\n{}", "Executing tools...".bright_yellow());

                use freecode_tools::executor::ToolExecutor;
                let executor = ToolExecutor::new(app.tool_registry.clone());
                let results = executor.execute_all(&tool_calls).await;

                for result in &results {
                    println!(
                        "{}",
                        Components::tool_result(&result.content, result.is_error)
                    );
                    full_response.push_str(&format!("\n[Tool: {}] {}", result.name, result.content));
                }

                // Add tool results to conversation for context
                for result in &results {
                    conversation.add_message(Message {
                        id: MessageId(freecode_core::utils::generate_short_id()),
                        role: MessageRole::Tool,
                        content: MessageContent::Parts(vec![ContentPart::ToolResult {
                            tool_use_id: result.tool_call_id.clone(),
                            content: result.content.clone(),
                            is_error: result.is_error,
                        }]),
                        timestamp: chrono::Utc::now(),
                        metadata: Default::default(),
                        model: None,
                        usage: None,
                    });
                }
            }

            // Add assistant message to conversation
            let assistant_content = if tool_calls.is_empty() {
                MessageContent::Text(full_response.clone())
            } else {
                let mut parts = vec![ContentPart::Text {
                    text: full_response.clone(),
                }];
                for tc in &tool_calls {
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
                model: Some(app.current_model.clone()),
                usage: None,
            });
        }
        Err(e) => {
            println!("\n{}", Components::error(&e.user_message()));
            return Err(e);
        }
    }

    println!();
    Ok(())
}

/// Handle slash commands. Returns true if should exit.
async fn handle_slash_command(app: &mut App, input: &str) -> freecode_core::Result<bool> {
    let parts: Vec<&str> = input.split_whitespace().collect();
    let command = parts[0].to_lowercase();
    let args = &parts[1..];

    match command.as_str() {
        "/help" | "/h" => {
            println!("{}", Components::help());
        }
        "/exit" | "/quit" | "/q" => {
            return Ok(true);
        }
        "/clear" | "/c" => {
            app.clear_conversation().await;
            println!("{}", Components::success("Conversation cleared"));
        }
        "/model" | "/m" => {
            if args.is_empty() {
                println!("Current model: {} ({})", app.current_model.cyan(), app.current_provider.yellow());
            } else {
                app.switch_model(args[0]).await?;
                println!("{}", Components::success(&format!("Switched to: {}", app.current_model)));
            }
        }
        "/provider" | "/p" => {
            if args.is_empty() {
                println!("Current provider: {}", app.current_provider.yellow());
            } else {
                app.switch_provider(args[0]).await?;
                println!("{}", Components::success(&format!("Switched to provider: {}", app.current_provider)));
            }
        }
        "/models" => {
            crate::commands::list_models(app, None).await?;
        }
        "/tools" | "/t" => {
            println!("{}", Components::section_header("Available Tools"));
            let tools = freecode_ai::tools::BuiltInTools::all();
            for tool in tools {
                println!("  {} - {}", tool.name.cyan(), tool.description);
            }
        }
        "/agent" | "/a" => {
            app.config.features.agent_mode = !app.config.features.agent_mode;
            let status = if app.config.features.agent_mode {
                "enabled"
            } else {
                "disabled"
            };
            println!("{}", Components::info("Agent mode", status));
        }
        "/status" | "/s" => {
            crate::commands::show_status(app).await?;
        }
        "/save" => {
            let path = args.first().map(|p| std::path::Path::new(*p));
            app.save_conversation(path).await?;
            println!("{}", Components::success("Conversation saved"));
        }
        "/diff" | "/d" => {
            let cwd = std::env::current_dir()?;
            match freecode_tools::git_ops::GitOps::diff(&cwd, false, None).await {
                Ok(diff) => println!("{}", diff),
                Err(e) => println!("{}", Components::error(&e.user_message())),
            }
        }
        "/commit" => {
            let cwd = std::env::current_dir()?;
            match freecode_tools::git_ops::GitOps::suggest_commit_message(&cwd).await {
                Ok(msg) => {
                    println!("Suggested commit message: {}", msg.cyan());
                    print!("Use this message? [y/N] ");
                    io::Write::flush(&mut std::io::stdout()).unwrap();
                    
                    let mut confirm = String::new();
                    std::io::stdin().read_line(&mut confirm).unwrap();
                    
                    if confirm.trim().to_lowercase() == "y" {
                        freecode_tools::git_ops::GitOps::commit(&cwd, &msg).await?;
                        println!("{}", Components::success(&format!("Committed: {}", msg)));
                    }
                }
                Err(e) => println!("{}", Components::error(&e.user_message())),
            }
        }
        "/config" => {
            crate::commands::config_command(app, None).await?;
        }
        _ => {
            println!("{}", Components::error(&format!("Unknown command: {}", command)));
            println!("Type {} for available commands.", "/help".cyan());
        }
    }

    Ok(false)
}
