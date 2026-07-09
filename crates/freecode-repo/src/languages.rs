/// Language-specific patterns and utilities
pub struct LanguageSupport;

impl LanguageSupport {
    /// Get comment syntax for a language
    pub fn comment_syntax(language: &str) -> Option<(&'static str, Option<&'static str>)> {
        // Returns (line_comment, block_comment_option)
        match language.to_lowercase().as_str() {
            "rust" | "c" | "cpp" | "java" | "go" | "javascript" | "typescript" | "swift" | "kotlin" | "scala" | "dart" => Some(("//", Some(("/*", "*/")))),
            "python" | "ruby" | "shell" | "bash" | "yaml" | "dockerfile" | "makefile" | "r" | "perl" => Some(("#", None)),
            "html" | "xml" => Some((None, Some(("<!--", "-->")))),
            "css" | "scss" | "sass" | "less" => Some((None, Some(("/*", "*/")))),
            "sql" => Some(("--", Some(("/*", "*/")))),
            "haskell" | "lua" => Some(("--", Some(("{-", "-}")))),
            "erlang" | "elixir" => Some(("%", None)),
            "lisp" | "clojure" | "scheme" | "racket" => Some((";", None)),
            "matlab" | "octave" => Some(("%", Some(("%{", "}%")))),
            "fortran" => Some(("!", None)),
            "julia" => Some(("#", Some(("#=", "=#")))),
            "fsharp" => Some(("//", Some(("(*", "*)")))),
            _ => None,
        }.map(|(line, block)| {
            (line.unwrap_or(""), block)
        })
    }

    /// Get file extensions for a language
    pub fn extensions(language: &str) -> Vec<&'static str> {
        match language.to_lowercase().as_str() {
            "rust" => vec!["rs"],
            "python" => vec!["py", "pyw", "pyi"],
            "javascript" => vec!["js", "mjs", "cjs", "jsx"],
            "typescript" => vec!["ts", "tsx", "mts"],
            "go" => vec!["go"],
            "java" => vec!["java"],
            "c" => vec!["c", "h"],
            "cpp" => vec!["cpp", "cc", "cxx", "hpp", "hxx"],
            "csharp" => vec!["cs"],
            "ruby" => vec!["rb", "erb"],
            "php" => vec!["php"],
            "swift" => vec!["swift"],
            "kotlin" => vec!["kt", "kts"],
            "scala" => vec!["scala", "sc"],
            "dart" => vec!["dart"],
            "html" => vec!["html", "htm"],
            "css" => vec!["css", "scss", "sass", "less"],
            "shell" => vec!["sh", "bash", "zsh", "fish"],
            "sql" => vec!["sql"],
            "markdown" => vec!["md", "markdown"],
            "yaml" => vec!["yaml", "yml"],
            "json" => vec!["json"],
            "xml" => vec!["xml"],
            "dockerfile" => vec!["dockerfile"],
            "haskell" => vec!["hs", "lhs"],
            "lua" => vec!["lua"],
            "elixir" => vec!["ex", "exs"],
            "erlang" => vec!["erl", "hrl"],
            "clojure" => vec!["clj", "cljs", "edn"],
            "julia" => vec!["jl"],
            "r" => vec!["r", "R"],
            "perl" => vec!["pl", "pm"],
            "matlab" => vec!["m"],
            "objc" => vec!["m", "mm"],
            _ => vec![],
        }
    }

    /// Check if language is typically compiled
    pub fn is_compiled(language: &str) -> bool {
        matches!(
            language.to_lowercase().as_str(),
            "rust" | "c" | "cpp" | "go" | "java" | "kotlin" | "swift" | "scala" | "dart" | "csharp" | "haskell" | "ocaml" | "fsharp"
        )
    }

    /// Check if language is typically interpreted
    pub fn is_interpreted(language: &str) -> bool {
        matches!(
            language.to_lowercase().as_str(),
            "python" | "ruby" | "javascript" | "typescript" | "php" | "perl" | "shell" | "bash" | "lua" | "r" | "elixir" | "clojure"
        )
    }

    /// Get typical test file patterns for a language
    pub fn test_patterns(language: &str) -> Vec<&'static str> {
        match language.to_lowercase().as_str() {
            "rust" => vec!["*_test.rs", "tests/**/*.rs"],
            "python" => vec!["test_*.py", "*_test.py", "tests/**/*.py"],
            "javascript" | "typescript" => vec!["*.test.*", "*.spec.*", "**/__tests__/**"],
            "go" => vec!["*_test.go"],
            "java" => vec!["*Test.java", "**/test/**/*.java"],
            "ruby" => vec!["*_spec.rb", "*_test.rb"],
            "elixir" => vec!["*_test.exs"],
            _ => vec![],
        }
    }
}
