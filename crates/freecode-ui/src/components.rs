use colored::Colorize;

/// UI components for terminal output
pub struct Components;

impl Components {
    /// Display a welcome banner
    pub fn welcome_banner(version: &str) -> String {
        let banner = format!(
            "{}\n{}\n{}\n{}\n{}",
            "╔══════════════════════════════════════════╗".bright_cyan(),
            "║                                          ║".bright_cyan(),
            format!("║        {} v{}        ║", "FreeCode".bold().bright_white(), version.bright_yellow()).bright_cyan(),
            "║     Your AI Coding Assistant            ║".bright_cyan(),
            "╚══════════════════════════════════════════╝".bright_cyan(),
        );
        banner
    }

    /// Display a section header
    pub fn section_header(title: &str) -> String {
        format!("\n{}\n{}", title.bold().underline(), "─".repeat(50).bright_black())
    }

    /// Display a code block
    pub fn code_block(code: &str, language: Option<&str>) -> String {
        let lang = language.unwrap_or("");
        let mut output = format!("\n{}\n", format!("``` {}", lang).bright_black());
        
        for (i, line) in code.lines().enumerate() {
            output.push_str(&format!("{} {}\n", format!("{:4}", i + 1).bright_black(), line));
        }
        
        output.push_str(&format!("{}\n", "```".bright_black()));
        output
    }

    /// Display a diff
    pub fn diff(old: &str, new: &str) -> String {
        let mut output = String::new();
        
        for line in old.lines() {
            output.push_str(&format!("{} {}\n", "-".red(), line.red()));
        }
        
        output.push_str(&format!("{}\n", "───".bright_black()));
        
        for line in new.lines() {
            output.push_str(&format!("{} {}\n", "+".green(), line.green()));
        }
        
        output
    }

    /// Display a tool call
    pub fn tool_call(name: &str, args: &str) -> String {
        format!(
            "\n{} {}\n{}",
            "▶".bright_blue(),
            name.bold().yellow(),
            args.bright_black()
        )
    }

    /// Display a tool result
    pub fn tool_result(content: &str, is_error: bool) -> String {
        if is_error {
            format!("{} {}\n{}", "✗".red(), "Error".red().bold(), content.red())
        } else {
            format!("{} {}\n{}", "✓".green(), "Result".green().bold(), content)
        }
    }

    /// Display a progress spinner (text-based)
    pub fn progress(step: usize, total: usize, description: &str) -> String {
        let width = 30;
        let filled = (step * width) / total.max(1);
        let bar = format!(
            "[{}{}]",
            "█".repeat(filled).green(),
            "░".repeat(width - filled).bright_black()
        );
        format!("{} {} {}/{}", bar, description, step, total)
    }

    /// Display a help message
    pub fn help() -> String {
        let mut help = String::new();
        help.push_str(&format!("\n{}", "Commands:".bold().underline()));
        help.push_str("\n  /help              Show this help message");
        help.push_str("\n  /exit, /quit       Exit FreeCode");
        help.push_str("\n  /clear             Clear the conversation");
        help.push_str("\n  /model <name>      Switch AI model");
        help.push_str("\n  /provider <name>   Switch AI provider");
        help.push_str("\n  /models            List available models");
        help.push_str("\n  /tools             List available tools");
        help.push_str("\n  /agent             Toggle agent mode");
        help.push_str("\n  /status            Show session status");
        help.push_str("\n  /save <file>       Save conversation to file");
        help.push_str("\n  /load <file>       Load conversation from file");
        help.push_str("\n  /diff              Show current changes");
        help.push_str("\n  /commit            Generate commit message");
        help.push_str("\n  /config            Show configuration");
        help.push_str("\n");
        help
    }

    /// Display an error message
    pub fn error(msg: &str) -> String {
        format!("{} {}\n", "✗ Error:".red().bold(), msg.red())
    }

    /// Display a warning message
    pub fn warning(msg: &str) -> String {
        format!("{} {}\n", "⚠ Warning:".yellow().bold(), msg.yellow())
    }

    /// Display an info message
    pub fn info(label: &str, msg: &str) -> String {
        format!("{} {}\n", format!("ℹ {}:", label).blue().bold(), msg)
    }

    /// Display a success message
    pub fn success(msg: &str) -> String {
        format!("{} {}\n", "✓".green().bold(), msg.green())
    }

    /// Display a prompt indicator
    pub fn prompt() -> String {
        format!("{}", "❯ ".bright_green().bold())
    }

    /// Display a thinking indicator
    pub fn thinking() -> String {
        format!("{}", "●●●".bright_yellow().blink())
    }
}
