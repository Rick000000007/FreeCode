use pulldown_cmark::{Event, Parser, Tag, TagEnd};
use std::collections::VecDeque;

/// Renders markdown content for terminal display
pub struct MarkdownRenderer;

impl MarkdownRenderer {
    pub fn new() -> Self {
        Self
    }

    /// Render markdown to terminal-formatted string
    pub fn render(&self, markdown: &str, width: usize) -> String {
        let parser = Parser::new(markdown);
        let mut output = String::new();
        let mut in_code_block = false;
        let mut code_language = String::new();
        let mut code_buffer = String::new();
        let mut list_level = 0;

        for event in parser {
            match event {
                Event::Start(tag) => {
                    match tag {
                        Tag::CodeBlock(lang) => {
                            in_code_block = true;
                            code_language = lang.to_string();
                            code_buffer.clear();
                        }
                        Tag::List(num) => {
                            list_level += 1;
                            if num.is_some() {
                                // Ordered list
                            }
                        }
                        Tag::Emphasis => {}
                        Tag::Strong => {}
                        Tag::Link { .. } => {}
                        _ => {}
                    }
                }
                Event::End(tag_end) => {
                    match tag_end {
                        TagEnd::CodeBlock => {
                            in_code_block = false;
                            if !code_buffer.is_empty() {
                                output.push_str(&self.render_code_block(&code_language, &code_buffer, width));
                                output.push('\n');
                            }
                            code_language.clear();
                            code_buffer.clear();
                        }
                        TagEnd::List(_) => {
                            list_level -= 1;
                        }
                        TagEnd::Heading(level) => {
                            output.push('\n');
                        }
                        _ => {}
                    }
                }
                Event::Text(text) => {
                    if in_code_block {
                        code_buffer.push_str(&text);
                    } else {
                        output.push_str(&text);
                    }
                }
                Event::Code(code) => {
                    output.push('`');
                    output.push_str(&code);
                    output.push('`');
                }
                Event::Html(html) => {
                    output.push_str(&html);
                }
                Event::SoftBreak | Event::HardBreak => {
                    if !in_code_block {
                        output.push('\n');
                    } else {
                        code_buffer.push('\n');
                    }
                }
                Event::Rule => {
                    output.push_str(&"─".repeat(width.min(80)));
                    output.push('\n');
                }
                _ => {}
            }
        }

        output
    }

    fn render_code_block(&self, language: &str, code: &str, _width: usize) -> String {
        let mut result = String::new();
        
        // Header with language
        if !language.is_empty() {
            result.push_str(&format!("\n{}\n", language));
        }
        
        result.push_str("```\n");
        
        // Code content with line numbers
        for (i, line) in code.lines().enumerate() {
            result.push_str(&format!("{:4} | {}\n", i + 1, line));
        }
        
        result.push_str("```\n");
        result
    }

    /// Strip markdown formatting and return plain text
    pub fn strip_markdown(markdown: &str) -> String {
        let parser = Parser::new(markdown);
        let mut text = String::new();

        for event in parser {
            match event {
                Event::Text(t) | Event::Code(t) => text.push_str(&t),
                Event::SoftBreak | Event::HardBreak => text.push('\n'),
                Event::Rule => text.push_str("\n---\n"),
                _ => {}
            }
        }

        text
    }

    /// Extract code blocks from markdown
    pub fn extract_code_blocks(markdown: &str) -> Vec<(String, String)> {
        let parser = Parser::new(markdown);
        let mut blocks = Vec::new();
        let mut in_code = false;
        let mut language = String::new();
        let mut buffer = String::new();

        for event in parser {
            match event {
                Event::Start(Tag::CodeBlock(lang)) => {
                    in_code = true;
                    language = lang.to_string();
                    buffer.clear();
                }
                Event::End(TagEnd::CodeBlock) => {
                    in_code = false;
                    blocks.push((language.clone(), buffer.clone()));
                }
                Event::Text(text) if in_code => buffer.push_str(&text),
                Event::SoftBreak | Event::HardBreak if in_code => buffer.push('\n'),
                _ => {}
            }
        }

        blocks
    }

    /// Wrap text to specified width
    pub fn wrap_text(text: &str, width: usize) -> String {
        let mut result = String::new();
        
        for line in text.lines() {
            if line.len() <= width {
                result.push_str(line);
                result.push('\n');
                continue;
            }

            let mut current_width = 0;
            for word in line.split_whitespace() {
                let word_width = unicode_width::UnicodeWidthStr::width(word);
                
                if current_width + word_width + 1 > width && current_width > 0 {
                    result.push('\n');
                    current_width = 0;
                }
                
                if current_width > 0 {
                    result.push(' ');
                    current_width += 1;
                }
                
                result.push_str(word);
                current_width += word_width;
            }
            result.push('\n');
        }

        result
    }
}

impl Default for MarkdownRenderer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_render_simple() {
        let renderer = MarkdownRenderer::new();
        let md = "# Hello\n\nThis is **bold** text.\n";
        let rendered = renderer.render(md, 80);
        assert!(rendered.contains("Hello"));
        assert!(rendered.contains("bold"));
    }

    #[test]
    fn test_extract_code_blocks() {
        let md = "```rust\nfn main() {}\n```\n\n```python\nprint('hi')\n```";
        let blocks = MarkdownRenderer::extract_code_blocks(md);
        assert_eq!(blocks.len(), 2);
        assert_eq!(blocks[0].0, "rust");
        assert!(blocks[0].1.contains("fn main()"));
    }

    #[test]
    fn test_strip_markdown() {
        let md = "# Title\n\n**Bold** and *italic* text.\n";
        let text = MarkdownRenderer::strip_markdown(md);
        assert!(!text.contains('#'));
        assert!(!text.contains("**"));
        assert!(text.contains("Bold"));
    }

    #[test]
    fn test_wrap_text() {
        let text = "This is a very long line that needs to be wrapped to fit within a smaller width.";
        let wrapped = MarkdownRenderer::wrap_text(text, 30);
        for line in wrapped.lines() {
            assert!(line.len() <= 30 || !line.contains(' '));
        }
    }
}
