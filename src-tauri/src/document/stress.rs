//! Opt-in, offline stress cases. No timing thresholds or resource permissions.
use std::{collections::HashSet, time::Instant};

use super::{MAX_DOCUMENT_BYTES, MAX_RENDERED_BYTES, render_selected};

fn render_case(label: &str, markdown: &str) -> String {
    let start = Instant::now();
    let (html, urls) = render_selected("stress.md", markdown).unwrap();
    assert!(urls.is_empty());
    assert!(html.len() <= MAX_RENDERED_BYTES);
    println!(
        "STRESS render {label} input_bytes={} html_bytes={} elapsed_ms={:.3}",
        markdown.len(),
        html.len(),
        start.elapsed().as_secs_f64() * 1000.0
    );
    html
}

#[test]
#[ignore = "explicit offline stress test"]
fn exact_document_boundary_and_rejection() {
    let prefix = "# Exact boundary\n\n```text\n";
    let suffix = "\nEND_BOUNDARY\n```\n";
    let mut source = format!(
        "{prefix}{}{suffix}",
        "x".repeat(MAX_DOCUMENT_BYTES - prefix.len() - suffix.len())
    );
    assert_eq!(source.len(), MAX_DOCUMENT_BYTES);
    let html = render_case("boundary", &source);
    assert!(html.contains("END_BOUNDARY"));
    assert!(
        html.contains(
            "x".repeat(MAX_DOCUMENT_BYTES - prefix.len() - suffix.len())
                .as_str()
        )
    );
    source.push('\n');
    assert!(render_selected("stress.md", &source).is_err());
    assert!(render_selected("stress.md", "text\0end").is_err());
    assert!(render_selected("stress.txt", "text").is_err());
    assert!(render_case("bom", "\u{feff}# BOM\n\nEND_BOM\n").contains("END_BOM"));
    println!("STRESS boundary over-limit, NUL and extension rejected");
}

#[test]
#[ignore = "explicit offline stress test"]
fn many_headings_tables_and_nested_lists() {
    let source = format!("{}END_HEADINGS\n", "## Repeated\n\nText.\n\n".repeat(4096));
    let html = render_case("headings", &source);
    let ids: Vec<_> = html
        .match_indices("id=\"arkhmd-anchor-")
        .map(|(index, prefix)| {
            let tail = &html[index + prefix.len()..];
            tail.split('"').next().unwrap()
        })
        .collect();
    assert_eq!(ids.len(), 4096);
    assert_eq!(ids.iter().copied().collect::<HashSet<_>>().len(), 4096);
    assert!(html.contains("END_HEADINGS"));

    let mut table = String::from("# Table\n\n| A | B | C |\n|---|---|---|\n");
    for _ in 0..2000 {
        table.push_str("| 1 | text | value |\n");
    }
    table.push_str("\nEND_TABLE\n");
    let html = render_case("table", &table);
    assert_eq!(html.matches("<tr>").count(), 2001);
    assert!(html.contains("END_TABLE"));

    let mut nested = String::from("# Nested list\n\n");
    for level in 0..24 {
        nested.push_str(&"  ".repeat(level));
        nested.push_str("- Item\n");
    }
    nested.push_str("\nEND_NESTED\n");
    let html = render_case("nested", &nested);
    assert_eq!(html.matches("<li>").count(), 24);
    assert!(html.contains("END_NESTED"));
}

#[test]
#[ignore = "explicit offline stress test"]
fn code_budget_fallback_preserves_all_blocks() {
    let source = format!(
        "# Code fallback\n\n```rust\n{}\nEND_LARGE_CODE\n```\n\n{}{}END_CODE\n",
        "x".repeat(17000),
        "```rust\nlet value = 42;\n```\n\n".repeat(80),
        "```text\ncopy example\n```\n\n".repeat(1020)
    );
    let html = render_case("code-limits", &source);
    assert_eq!(html.matches("<pre>").count(), 1101);
    assert!(html.contains("x".repeat(17000).as_str()));
    assert!(html.contains("END_LARGE_CODE"));
    assert!(html.contains("END_CODE"));
    let spans = html.matches("class=\"syntax-").count();
    assert!((1..=4000).contains(&spans));
    assert!(html.contains("<code class=\"language-Rust\">let value = 42;"));
    println!("STRESS code blocks=1101 spans={spans}");
}
