use syntect::easy::HighlightLines;
use syntect::highlighting::{Style, ThemeSet};
use syntect::parsing::SyntaxSet;
use syntect::util::LinesWithEndings;

/// Syntax highlighter for code blocks
pub struct SyntaxHighlighter {
    syntax_set: SyntaxSet,
    theme_set: ThemeSet,
}

impl SyntaxHighlighter {
    pub fn new() -> Self {
        Self {
            syntax_set: SyntaxSet::load_defaults_newlines(),
            theme_set: ThemeSet::load_defaults(),
        }
    }

    /// Highlight code with the given language
    pub fn highlight(&self, code: &str, language: &str) -> String {
        let syntax = self.syntax_set
            .find_syntax_by_token(language)
            .or_else(|| self.syntax_set.find_syntax_by_first_line(code))
            .unwrap_or_else(|| self.syntax_set.find_syntax_plain_text());

        let theme = &self.theme_set.themes["base16-ocean.dark"];
        let mut highlighter = HighlightLines::new(syntax, theme);

        let mut output = String::new();
        for line in LinesWithEndings::from(code) {
            let highlighted = highlighter.highlight_line(line, &self.syntax_set).unwrap_or_default();
            let escaped = syntect::util::as_24_bit_terminal_escaped(&highlighted[..], false);
            output.push_str(&escaped);
        }

        // Reset terminal colors
        output.push_str("\x1b[0m");
        output
    }

    /// Check if a language is supported
    pub fn is_language_supported(&self, language: &str) -> bool {
        self.syntax_set.find_syntax_by_token(language).is_some()
    }

    /// List supported languages
    pub fn supported_languages(&self) -> Vec<String> {
        self.syntax_set
            .syntaxes()
            .iter()
            .map(|s| s.name.clone())
            .collect()
    }

    /// Highlight with a specific theme
    pub fn highlight_with_theme(&self, code: &str, language: &str, theme_name: &str) -> String {
        let syntax = self.syntax_set
            .find_syntax_by_token(language)
            .unwrap_or_else(|| self.syntax_set.find_syntax_plain_text());

        let theme = self.theme_set.themes
            .get(theme_name)
            .unwrap_or(&self.theme_set.themes["base16-ocean.dark"]);

        let mut highlighter = HighlightLines::new(syntax, theme);

        let mut output = String::new();
        for line in LinesWithEndings::from(code) {
            let highlighted = highlighter.highlight_line(line, &self.syntax_set).unwrap_or_default();
            let escaped = syntect::util::as_24_bit_terminal_escaped(&highlighted[..], false);
            output.push_str(&escaped);
        }

        output.push_str("\x1b[0m");
        output
    }

    /// Get available themes
    pub fn available_themes(&self) -> Vec<&str> {
        self.theme_set.themes.keys().map(|k| k.as_str()).collect()
    }
}

impl Default for SyntaxHighlighter {
    fn default() -> Self {
        Self::new()
    }
}

/// Simple fallback syntax highlighter that uses ANSI colors
pub struct SimpleHighlighter;

impl SimpleHighlighter {
    /// Apply basic syntax highlighting using ANSI escape codes
    pub fn highlight_basic(code: &str, language: &str) -> String {
        let mut output = String::new();
        let lines: Vec<&str> = code.lines().collect();
        let max_line_num_width = lines.len().to_string().len();

        for (i, line) in lines.iter().enumerate() {
            let line_num = format!("{:>width$}", i + 1, width = max_line_num_width);
            let highlighted_line = Self::highlight_line(line, language);
            output.push_str(&format!("\x1b[90m{} |\x1b[0m {}\n", line_num, highlighted_line));
        }

        output
    }

    fn highlight_line(line: &str, _language: &str) -> String {
        let mut result = String::new();
        let mut in_string = false;
        let mut in_comment = false;
        let mut chars = line.chars().peekable();

        while let Some(ch) = chars.next() {
            // Handle comments
            if ch == '/' && chars.peek() == Some(&'/') && !in_string {
                in_comment = true;
                result.push_str("\x1b[90m//");
                chars.next();
                continue;
            }

            if in_comment {
                result.push(ch);
                continue;
            }

            // Handle strings
            if ch == '"' || ch == '\'' {
                if in_string {
                    result.push(ch);
                    result.push_str("\x1b[0m");
                    in_string = false;
                } else {
                    result.push_str("\x1b[33m");
                    result.push(ch);
                    in_string = true;
                }
                continue;
            }

            if in_string {
                result.push(ch);
                continue;
            }

            // Handle keywords
            if ch.is_alphabetic() {
                let mut word = String::new();
                word.push(ch);
                while let Some(&next) = chars.peek() {
                    if next.is_alphanumeric() || next == '_' {
                        word.push(next);
                        chars.next();
                    } else {
                        break;
                    }
                }

                if Self::is_keyword(&word) {
                    result.push_str("\x1b[35m");
                    result.push_str(&word);
                    result.push_str("\x1b[0m");
                } else if word.parse::<f64>().is_ok() {
                    result.push_str("\x1b[36m");
                    result.push_str(&word);
                    result.push_str("\x1b[0m");
                } else {
                    result.push_str(&word);
                }
                continue;
            }

            result.push(ch);
        }

        result
    }

    fn is_keyword(word: &str) -> bool {
        let keywords = [
            "fn", "let", "mut", "const", "if", "else", "for", "while", "loop", "match",
            "return", "struct", "enum", "impl", "trait", "use", "mod", "pub", "self", "Self",
            "super", "crate", "async", "await", "move", "where", "type", "unsafe", "ref",
            "continue", "break", "yield", "macro", "static", "dyn", "as", "in", "true", "false",
            "function", "var", "const", "let", "class", "interface", "extends", "import",
            "from", "export", "default", "new", "this", "try", "catch", "throw", "finally",
            "def", "end", "do", "begin", "rescue", "module", "require", "include",
            "void", "int", "char", "float", "double", "long", "short", "unsigned", "signed",
            "sizeof", "typedef", "extern", "volatile", "register", "inline", "restrict",
            "public", "private", "protected", "package", "import", "final", "abstract",
            "implements", "instanceof", "synchronized", "native", "strictfp", "transient",
            "throws", "extends",
        ];
        keywords.contains(&word)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_highlighter() {
        let code = "fn main() {\n    let x = 42;\n}";
        let highlighted = SimpleHighlighter::highlight_basic(code, "rust");
        assert!(highlighted.contains("fn"));
        assert!(highlighted.contains("main"));
        assert!(highlighted.contains("42"));
    }

    #[test]
    fn test_syntax_highlighter_creation() {
        let highlighter = SyntaxHighlighter::new();
        assert!(highlighter.is_language_supported("rust"));
        assert!(highlighter.is_language_supported("python"));
        assert!(!highlighter.is_language_supported("notareallanguage"));
    }
}
