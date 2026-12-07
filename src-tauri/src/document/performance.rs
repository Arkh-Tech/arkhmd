//! Explicit release-mode benchmark of the real offline document pipeline.
use std::{hint::black_box, time::Instant};

use super::render_selected;

const SECTION: &str = "## Seção\n\nTexto de referência com **negrito**, `código` e Unicode: ação.\n\n- Primeiro item\n- Segundo item\n\n| A | B |\n|---|---|\n| 1 | 2 |\n\n> [!NOTE]\n> Informação.\n\n";
const CODE: &str =
    "fn main() {\n    let message = \"ArkhMD\";\n    println!(\"{}\", message);\n}\n";

fn prose(target: usize) -> String {
    SECTION.repeat(target / SECTION.len())
}

fn code(language: &str) -> String {
    let block = format!("```{language}\n{CODE}```\n\n");
    block.repeat(12)
}

fn measure(name: &str, markdown: &str, iterations: usize) {
    let mut times = Vec::with_capacity(iterations);
    let mut html_bytes = 0;
    let mut spans = 0;
    for _ in 0..iterations {
        let start = Instant::now();
        let (html, urls) = render_selected("benchmark.md", black_box(markdown)).unwrap();
        let elapsed = start.elapsed().as_secs_f64() * 1000.0;
        assert!(urls.is_empty());
        html_bytes = html.len();
        spans = html.matches("class=\"syntax-").count();
        let _ = black_box(&html);
        times.push(elapsed);
    }
    let first = times[0];
    times.sort_by(f64::total_cmp);
    let median = times[times.len() / 2];
    let max = times[times.len() - 1];
    println!(
        "BENCH {name} input_bytes={} html_bytes={html_bytes} spans={spans} n={iterations} first_ms={first:.3} median_ms={median:.3} max_ms={max:.3}",
        markdown.len()
    );
    if name == "rust" || name == "rust-first" {
        assert!(spans > 0, "fixture did not exercise syntax coloring");
    } else if name == "plain-code" {
        assert_eq!(spans, 0, "plain fixture must not be colored");
    }
}

#[test]
#[ignore = "explicit performance measurement; no timing assertions"]
fn offline_render_baseline() {
    // Run this test alone in a fresh process. Only the first Rust case is
    // cold with respect to Syntect's process-local grammar cache.
    measure("rust-first", &code("rust"), 1);
    measure("plain-code", &code("text"), 9);
    measure("rust", &code("rust"), 9);
    measure("prose-16k", &prose(16 * 1024), 9);
    measure("prose-256k", &prose(256 * 1024), 9);
    measure("prose-1m", &prose(1024 * 1024), 5);
}

// Native V49 baseline from the maintainer, 2026-12-07. No timing assertions:
// the output size and span count guard against accidentally doing less work.
#[test]
fn baseline_fixture_output_shape_is_preserved() {
    for (markdown, input_bytes, html_bytes, spans) in [
        (code("text"), 1008, 1476, 0),
        (code("rust"), 1008, 5700, 120),
        (prose(16 * 1024), 16320, 40596, 0),
        (prose(256 * 1024), 262140, 654238, 0),
        (prose(1024 * 1024), 1048560, 2620288, 0),
    ] {
        assert_eq!(markdown.len(), input_bytes);
        let (html, urls) = render_selected("benchmark.md", &markdown).unwrap();
        assert!(urls.is_empty());
        assert_eq!(html.len(), html_bytes);
        assert_eq!(html.matches("class=\"syntax-").count(), spans);
    }
}
