//! Bounded, offline syntax coloring. The output still passes through Ammonia.
use pulldown_cmark::{CodeBlockKind, Event, Tag, TagEnd};
use std::sync::OnceLock;
use syntect::parsing::{ParseState, Scope, ScopeStack, SyntaxSet};

const MAX_BLOCK_BYTES: usize = 16 * 1024;
const MAX_LINE_BYTES: usize = 2048;
const MAX_DOCUMENT_BYTES: usize = 128 * 1024;
const MAX_BLOCKS: usize = 64;
const MAX_OPERATIONS: usize = 8192;
const MAX_SPANS: usize = 4000;
static SYNTAXES: OnceLock<SyntaxSet> = OnceLock::new();
type TokenRules = Vec<(Scope, &'static str)>;
// Only the ten constant prefixes are cached; never cache document contents,
// parser state, or attacker-controlled grammar tokens.
static TOKEN_RULES: OnceLock<Option<TokenRules>> = OnceLock::new();

const TOKENS: [(&str, &str); 10] = [
    ("comment", "syntax-comment"),
    ("string", "syntax-string"),
    ("constant.numeric", "syntax-number"),
    ("constant", "syntax-constant"),
    ("keyword", "syntax-keyword"),
    ("storage", "syntax-keyword"),
    ("entity.name.function", "syntax-function"),
    ("support.function", "syntax-function"),
    ("entity.name", "syntax-type"),
    ("support.type", "syntax-type"),
];

pub(super) fn allowed_class(value: &str) -> bool {
    TOKENS.iter().any(|(_, class)| *class == value)
}

/// Display metadata only, independent of grammar availability or coloring budget.
/// Return literal classes, never copy an untrusted fence token into HTML.
pub(super) fn language_class(token: &str) -> Option<&'static str> {
    if token.len() > 32 {
        return None;
    }
    Some(match token.to_ascii_lowercase().as_str() {
        "rust" | "rs" => "language-Rust",
        "typescript" | "ts" => "language-TypeScript",
        "tsx" => "language-TSX",
        "javascript" | "js" | "mjs" | "cjs" => "language-JavaScript",
        "jsx" => "language-JSX",
        "python" | "py" => "language-Python",
        "c" => "language-C",
        "cpp" | "c++" | "cxx" | "hpp" => "language-C++",
        "cs" | "csharp" | "c#" => "language-C#",
        "java" => "language-Java",
        "kotlin" | "kt" => "language-Kotlin",
        "swift" => "language-Swift",
        "go" | "golang" => "language-Go",
        "php" => "language-PHP",
        "ruby" | "rb" => "language-Ruby",
        "html" | "htm" => "language-HTML",
        "css" => "language-CSS",
        "scss" => "language-SCSS",
        "sass" => "language-Sass",
        "xml" => "language-XML",
        "sql" => "language-SQL",
        "bash" => "language-Bash",
        "sh" | "shell" => "language-Shell",
        "zsh" => "language-Zsh",
        "powershell" | "ps1" => "language-PowerShell",
        "json" => "language-JSON",
        "jsonc" => "language-JSONC",
        "yaml" | "yml" => "language-YAML",
        "toml" => "language-TOML",
        "ini" => "language-INI",
        "markdown" | "md" => "language-Markdown",
        "dockerfile" => "language-Dockerfile",
        "makefile" | "make" => "language-Makefile",
        "diff" | "patch" => "language-Diff",
        "lua" => "language-Lua",
        "perl" | "pl" => "language-Perl",
        "r" => "language-R",
        "text" | "txt" | "plaintext" | "plain" => "language-PlainText",
        _ => return None,
    })
}

fn token_class(stack: &ScopeStack, rules: &[(Scope, &'static str)]) -> Option<&'static str> {
    // Prefer the innermost recognized scope, with specific prefixes first.
    for scope in stack.as_slice().iter().rev() {
        for (prefix, class) in rules {
            if prefix.is_prefix_of(*scope) {
                return Some(*class);
            }
        }
    }
    None
}

fn escape(output: &mut String, text: &str) {
    for c in text.chars() {
        match c {
            '&' => output.push_str("&amp;"),
            '<' => output.push_str("&lt;"),
            '>' => output.push_str("&gt;"),
            _ => output.push(c),
        }
    }
}

#[derive(Default)]
struct Budget {
    bytes: usize,
    blocks: usize,
    operations: usize,
    spans: usize,
}

fn append_run(
    output: &mut String,
    text: &str,
    class: Option<&str>,
    budget: &mut Budget,
) -> Option<()> {
    if text.is_empty() {
        return Some(());
    }
    if let Some(class) = class {
        if budget.spans >= MAX_SPANS {
            return None;
        }
        budget.spans += 1;
        output.push_str("<span class=\"");
        output.push_str(class);
        output.push_str("\">");
        escape(output, text);
        output.push_str("</span>");
    } else {
        escape(output, text);
    }
    Some(())
}

fn highlighted(code: &str, info: &str, budget: &mut Budget) -> Option<String> {
    let token = info.split_whitespace().next()?;
    if code.is_empty()
        || code.len() > MAX_BLOCK_BYTES
        || token.len() > 32
        || !token
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"_+-#".contains(&c))
        || budget.blocks >= MAX_BLOCKS
        || budget.bytes + code.len() > MAX_DOCUMENT_BYTES
        || budget.operations >= MAX_OPERATIONS
        || budget.spans >= MAX_SPANS
        || code
            .split_inclusive('\n')
            .any(|line| line.len() > MAX_LINE_BYTES)
    {
        return None;
    }
    let token = token.to_ascii_lowercase();
    let alias = match token.as_str() {
        "sh" | "bash" | "shell" | "zsh" => "sh",
        "c++" => "cpp",
        "c#" => "cs",
        "javascript" => "js",
        "typescript" => "ts",
        "python" => "py",
        "rust" => "rs",
        "text" | "txt" | "plaintext" => return None,
        other => other,
    };
    // Charge failed attempts too; a fallback must not reset the budget.
    budget.blocks += 1;
    budget.bytes += code.len();
    let syntaxes = SYNTAXES.get_or_init(SyntaxSet::load_defaults_newlines);
    let syntax = syntaxes.find_syntax_by_token(alias)?;
    let rules = TOKEN_RULES
        .get_or_init(|| {
            TOKENS
                .iter()
                .map(|(prefix, class)| Scope::new(prefix).ok().map(|scope| (scope, *class)))
                .collect::<Option<_>>()
        })
        .as_deref()?;
    let mut parser = ParseState::new(syntax);
    let mut stack = ScopeStack::new();
    let mut output = String::from("<pre><code");
    if let Some(class) = info.split_whitespace().next().and_then(language_class) {
        output.push_str(" class=\"");
        output.push_str(class);
        output.push('"');
    }
    output.push('>');
    for line in code.split_inclusive('\n') {
        let operations = parser.parse_line(line, syntaxes).ok()?;
        if operations.len() > MAX_OPERATIONS - budget.operations {
            budget.operations = MAX_OPERATIONS;
            return None;
        }
        budget.operations += operations.len();
        let mut start = 0;
        for (end, op) in operations {
            append_run(
                &mut output,
                line.get(start..end)?,
                token_class(&stack, rules),
                budget,
            )?;
            stack.apply(&op).ok()?;
            if stack.len() > 128 {
                return None;
            }
            start = end;
        }
        append_run(
            &mut output,
            line.get(start..)?,
            token_class(&stack, rules),
            budget,
        )?;
    }
    output.push_str("</code></pre>\n");
    Some(output)
}

/// Consume the existing event buffer directly. Only a candidate fenced block
/// needs lookahead; an uncolored block stays in the original iterator.
pub(super) fn color_blocks<'a>(events: Vec<Event<'a>>) -> impl Iterator<Item = Event<'a>> {
    let mut budget = Budget::default();
    let mut events = events.into_iter();
    std::iter::from_fn(move || {
        let event = events.next()?;
        let Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(info))) = &event else {
            return Some(event);
        };
        // These fences never use Syntect, even in the original implementation.
        // Avoid copying their text, but still emit the exact original events.
        if info.split_whitespace().next().is_none_or(|token| {
            ["text", "txt", "plaintext"]
                .iter()
                .any(|plain| token.eq_ignore_ascii_case(plain))
        }) || budget.blocks >= MAX_BLOCKS
            || budget.bytes >= MAX_DOCUMENT_BYTES
            || budget.operations >= MAX_OPERATIONS
            || budget.spans >= MAX_SPANS
        {
            return Some(event);
        }
        let mut code = String::new();
        let mut count = 0;
        for next in events.as_slice() {
            let Event::Text(text) = next else {
                break;
            };
            if text.len() > MAX_BLOCK_BYTES - code.len() {
                return Some(event);
            }
            code.push_str(text);
            count += 1;
        }
        if matches!(
            events.as_slice().get(count),
            Some(Event::End(TagEnd::CodeBlock))
        ) && let Some(html) = highlighted(&code, info, &mut budget)
        {
            // Discard exactly the text events and the matching end event.
            // On fallback nothing was consumed, so even malformed sequences
            // are forwarded unchanged on subsequent calls.
            let _ = events.nth(count);
            return Some(Event::Html(html.into()));
        }
        Some(event)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // V49 event-buffer algorithm retained only as a regression oracle. Both
    // paths use the same syntax renderer so this checks traversal and fallback.
    fn legacy_color_blocks(events: Vec<Event<'_>>) -> Vec<Event<'_>> {
        let mut budget = Budget::default();
        let mut result = Vec::with_capacity(events.len());
        let mut events = events.into_iter().peekable();
        while let Some(event) = events.next() {
            let Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(info))) = &event else {
                result.push(event);
                continue;
            };
            let mut original = Vec::new();
            let mut code = String::new();
            let mut oversized = false;
            while let Some(Event::Text(_)) = events.peek() {
                let Some(Event::Text(text)) = events.next() else {
                    unreachable!()
                };
                // Never duplicate a large block just to discover it exceeds our limit.
                if !oversized {
                    if text.len() > MAX_BLOCK_BYTES - code.len() {
                        code.clear();
                        oversized = true;
                    } else {
                        code.push_str(&text);
                    }
                }
                original.push(Event::Text(text));
            }
            if matches!(events.peek(), Some(Event::End(TagEnd::CodeBlock))) {
                let end = events.next().expect("peeked end of block");
                let colored = if oversized {
                    None
                } else {
                    highlighted(&code, info, &mut budget)
                };
                if let Some(html) = colored {
                    result.push(Event::Html(html.into()));
                    continue;
                }
                result.push(event);
                result.extend(original);
                result.push(end);
            } else {
                result.push(event);
                result.extend(original);
            }
        }
        result
    }

    #[test]
    fn streamed_events_match_v49_buffered_events() {
        use pulldown_cmark::{Options, Parser, html};

        let mixed = format!(
            "# Título\n\n> [!TIP]\n> Teste\n\n```rust\nfn main() {{ let s = \"<&> ação\"; }}\n```\n\n```TEXT\n<&>\n```\n\n```unknown\nx\n```\n\n    indented\n\n```rust\n{}\n```\n\n{}\n\n```rs\nlet last = 1;\n",
            "x".repeat(MAX_BLOCK_BYTES + 1),
            "```rust\nlet x = 1;\n```\n\n".repeat(MAX_BLOCKS + 2)
        );
        let options = Options::ENABLE_TABLES
            | Options::ENABLE_STRIKETHROUGH
            | Options::ENABLE_TASKLISTS
            | Options::ENABLE_GFM;
        let events: Vec<_> = Parser::new_ext(&mixed, options).collect();
        let mut expected = String::new();
        html::push_html(
            &mut expected,
            legacy_color_blocks(events.clone()).into_iter(),
        );
        let mut actual = String::new();
        html::push_html(&mut actual, color_blocks(events));
        assert_eq!(actual, expected);
    }

    #[test]
    fn rust_escapes_code_and_preserves_unicode_and_whitespace() {
        let code = "fn main() {\n\tlet s = \"<&> ação 🦀\";\n}\n";
        let html = highlighted(code, "rust", &mut Budget::default()).unwrap();
        assert!(html.contains("syntax-keyword"));

        assert!(html.contains('\t'));
        let text = html.replace("</span>", "");
        let mut plain = String::new();
        let mut rest = text.as_str();
        while let Some((before, after)) = rest.split_once("<span class=\"") {
            plain.push_str(before);
            rest = after.split_once("\">").unwrap().1;
        }
        plain.push_str(rest);
        let mut expected = String::from("<pre><code class=\"language-Rust\">");
        escape(&mut expected, code);
        expected.push_str("</code></pre>\n");
        assert_eq!(plain, expected);
    }

    #[test]
    fn unknown_plain_and_oversized_blocks_fall_back() {
        let mut budget = Budget::default();
        assert!(highlighted("let x = 1;\n", "unknown-arkhmd-language", &mut budget).is_none());
        assert!(highlighted("plain\n", "text", &mut budget).is_none());
        assert!(highlighted(&"a".repeat(MAX_LINE_BYTES + 1), "rust", &mut budget).is_none());
        budget.blocks = MAX_BLOCKS;
        assert!(highlighted("fn main() {}\n", "rust", &mut budget).is_none());
    }
}

#[cfg(test)]
mod language_tests {
    use super::language_class;

    #[test]
    fn labels_are_finite_and_normalized() {
        for (token, class) in [
            ("RS", "language-Rust"),
            ("ts", "language-TypeScript"),
            ("c++", "language-C++"),
            ("C#", "language-C#"),
            ("yml", "language-YAML"),
            ("plaintext", "language-PlainText"),
        ] {
            assert_eq!(language_class(token), Some(class));
            assert_eq!(language_class(&class[9..]), Some(class));
        }
        for token in [
            "",
            "unknown",
            "rust other",
            "<script>",
            "arkhmd-code-actions",
        ] {
            assert_eq!(language_class(token), None);
        }
        assert_eq!(language_class(&"x".repeat(33)), None);
    }
}
