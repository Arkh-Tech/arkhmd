mod alerts;
mod anchors;
pub(crate) mod external_links;
mod highlight;
pub(crate) mod local_images;
pub(crate) mod remote_images;
mod security;

use pulldown_cmark::{Event, Options, Parser, html};

/// Convert Markdown into a sanitized HTML fragment, never a privileged document.
pub fn render(markdown: &str) -> (String, Vec<String>) {
    render_with_images(markdown, None)
}

pub(crate) fn render_with_images(
    markdown: &str,
    images: Option<local_images::LocalImages>,
) -> (String, Vec<String>) {
    render_with_resources(markdown, images, None)
}

pub(crate) fn render_with_resources(
    markdown: &str,
    images: Option<local_images::LocalImages>,
    remote: Option<remote_images::SharedRemoteImages>,
) -> (String, Vec<String>) {
    let options = Options::ENABLE_TABLES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_GFM;
    let mut events: Vec<_> = Parser::new_ext(markdown, options)
        .map(|event| match event {
            Event::TaskListMarker(true) => Event::Text("☑ ".into()),
            Event::TaskListMarker(false) => Event::Text("☐ ".into()),
            other => alerts::decorate(other),
        })
        .collect();
    anchors::assign_heading_ids(&mut events);
    let mut output = String::new();
    html::push_html(&mut output, highlight::color_blocks(events).into_iter());
    security::sanitize(&output, images, remote)
}

#[cfg(test)]
mod tests {
    use super::render;

    #[test]
    fn renders_markdown_and_safe_html() {
        let (html, _) = render(
            "# Título\n\n**forte** *ênfase* ~~riscado~~\n\n| A | B |\n|---|---|\n| 1 | 2 |\n\n- [x] feito\n- [ ] pendente\n\n```\n<script>literal</script>\n```\n\n<details><summary>Mais</summary><p style=\"color: green\">Texto</p></details>",
        );
        for expected in [
            "<h1 id=\"arkhmd-anchor-título\">Título</h1>",
            "<strong>forte</strong>",
            "<em>ênfase</em>",
            "<del>riscado</del>",
            "<table>",
            "☑",
            "☐",
            "&lt;script&gt;literal&lt;/script&gt;",
            "<details>",
            "<summary>Mais</summary>",
            "style=\"color:green\"",
        ] {
            assert!(html.contains(expected), "missing {expected}: {html}");
        }
    }

    #[test]
    fn syntax_classes_are_inert_and_code_does_not_create_links_or_images() {
        let (html, urls) = render(
            "```rust\nfn main() { let s = \"<img src='https://example.test/x'>\"; }\n```\n\n<span class=\"arkhmd-search-hit\">bad</span><span class=\"syntax-string other\">bad</span>",
        );
        assert!(html.contains("class=\"syntax-keyword\""));
        assert!(!html.contains("<img"));
        assert!(!html.contains("arkhmd-search-hit"));
        assert!(!html.contains("syntax-string other"));
        assert!(urls.is_empty());
        let (plain, _) = render("```unknown-arkhmd-language\n<x>&ação\n```");
        assert!(plain.contains("<pre><code>&lt;x&gt;&amp;ação\n</code></pre>"));
    }

    #[test]
    fn removes_active_content_and_resource_urls() {
        let (html, _) = render(
            r#"<script>alert(1)</script><style>@import 'https://evil.test';</style><iframe src="https://evil.test"></iframe><img src="file:///etc/passwd" onerror="alert(1)"><svg><a href="javascript:alert(1)">x</a></svg><form action="https://evil.test"><input name="secret"></form><a href="https://example.test/" target="_blank" onclick="alert(1)">link</a><p id="app" style="background:url(https://evil.test);color:green;position:fixed">ok</p>"#,
        );
        for denied in [
            "<script",
            "<style",
            "<iframe",
            "<img",
            "<svg",
            "<form",
            "<input",
            "href=\"https:",
            "target=",
            "src=",
            "onclick",
            "onerror",
            "evil.test",
            "file:///",
            "position:",
            "background:",
            "id=\"app\"",
        ] {
            assert!(!html.contains(denied), "found {denied}: {html}");
        }
        assert!(html.contains("style=\"color:green\""));
        assert!(html.contains("href=\"#arkhmd-external-1\""));
        assert!(html.contains("https://example.test/"));
        assert!(html.contains("link"));
    }

    #[test]
    fn renders_internal_anchors_and_unique_markdown_heading_ids() {
        let (html, _) = render(
            "[Ir](#instalação) [Repetido](#instalação-1) [Codificado](#instala%C3%A7%C3%A3o)\n\n## Instalação\n\n## Instalação\n\n## Instalação-1\n\n<h2 id=\"manual\">Manual</h2><a href=\"#manual\">Ir</a><a id=\"custom\"></a>",
        );
        for expected in [
            "id=\"arkhmd-anchor-instalação\"",
            "id=\"arkhmd-anchor-instalação-1\"",
            "id=\"arkhmd-anchor-instalação-1-1\"",
            "href=\"#arkhmd-anchor-instalação\"",
            "href=\"#arkhmd-anchor-instalação-1\"",
            "id=\"arkhmd-anchor-manual\"",
            "href=\"#arkhmd-anchor-manual\"",
            "id=\"arkhmd-anchor-custom\"",
        ] {
            assert!(html.contains(expected), "missing {expected}: {html}");
        }
        assert_eq!(
            html.matches("href=\"#arkhmd-anchor-instalação\"").count(),
            2
        );
    }

    #[test]
    fn external_links_are_inert_references_in_markdown_and_html() {
        let (html, urls) = render(
            "[Site](https://example.test/?a=1&b=2)\n\n<a href=\"https://example.test/?a=1&amp;b=2\" target=\"_blank\">HTML</a>\n\n<a href=\"file:///tmp/x\">file</a><a href=\"https://user@host.test\">credentials</a><a id=\"arkhmd-external-1\">collision</a>",
        );
        assert_eq!(urls, vec!["https://example.test/?a=1&b=2".to_owned()]);
        assert_eq!(html.matches("href=\"#arkhmd-external-1\"").count(), 2);
        assert_eq!(html.matches("id=\"arkhmd-external-1\"").count(), 1);
        assert!(html.contains("https://example.test/?a=1&amp;b=2"));
        for denied in [
            "href=\"https:",
            "href=\"http:",
            "file:///",
            "user@host",
            "target=",
        ] {
            assert!(!html.contains(denied), "found {denied}: {html}");
        }
    }

    #[test]
    fn embeds_only_scoped_raster_resources_and_preserves_links() {
        use std::path::Path;
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("examples")
            .canonicalize()
            .unwrap();
        let images = super::local_images::LocalImages::new(root.clone(), || true);
        let source = r#"# Título

![PNG](images/arkh-sample.png)

<img src="images/imagem%20com%20espaço.png" alt="Acentuação" width="180" onerror="alert(1)" srcset="https://evil.test/a.png 2x">

<img src="https://evil.test/a.png" alt="remota">
<img src="../icons/32x32.png" alt="travessia">
<img src="data:image/png;base64,ATTACK" alt="data">
<img src="file:///tmp/a.png" alt="arquivo">
<img src="images/missing.png" alt="ausente">

[Interno](#título) [Externo](https://example.org/)"#;
        let (html, urls) = super::render_with_images(source, Some(images));
        assert_eq!(html.matches("src=\"data:image/png;base64,").count(), 2);
        assert!(html.contains("width=\"180\""));
        assert!(html.contains("alt=\"Acentuação\""));
        assert!(html.contains("href=\"#arkhmd-anchor-título\""));
        assert!(html.contains("href=\"#arkhmd-external-1\""));
        assert_eq!(urls, vec!["https://example.org/".to_owned()]);
        for forbidden in [
            "onerror=",
            "srcset=",
            "src=\"https:",
            "src=\"file:",
            "src=\"../",
            "ATTACK",
        ] {
            assert!(!html.contains(forbidden), "found {forbidden}");
        }
        let denied = super::local_images::LocalImages::new(root, || false);
        let (html, _) = super::render_with_images(source, Some(denied));
        assert!(!html.contains("src="));
        assert!(html.contains("alt=\"PNG\""));
    }

    #[test]
    fn blocks_obfuscated_and_relative_resources() {
        let (html, _) = render(
            r#"<a href="java&#x73;cript:alert(1)">x</a><a href="../../secret">y</a><img srcset="//evil.test/a 1x"><p style="color:gr\65 en; text-align:center; font-weight:700; color:var(--secret)">z</p>"#,
        );
        assert!(!html.contains("href="));
        assert!(!html.contains("srcset"));
        assert!(!html.contains("var("));
        assert!(html.contains("style=\"text-align:center;font-weight:700\""));
    }
}

#[cfg(test)]
mod language_tests {
    use super::render;

    #[test]
    fn labels_survive_coloring_and_plain_fallback() {
        let source = format!(
            "```rs title=ignored\nfn main() {{}}\n```\n\n```RUST\n{}\n```\n\n```text\n<&> ação\n```\n\n```unknown\nx\n```\n\n```\nx\n```",
            "x".repeat(2049)
        );
        let (html, urls) = render(&source);
        assert_eq!(html.matches("class=\"language-Rust\"").count(), 2);
        assert!(html.contains("class=\"syntax-keyword\""));
        assert!(html.contains("class=\"language-PlainText\">&lt;&amp;&gt; ação"));
        assert_eq!(html.matches("<pre><code>x\n</code></pre>").count(), 2);
        assert!(!html.contains("title=ignored"));
        assert!(urls.is_empty());
    }

    #[test]
    fn only_finite_code_classes_survive_sanitization() {
        let (html, _) = render(
            r#"<pre><code class="language-js">ok</code></pre>
<pre><code class="language-rust arkhmd-code-actions">bad</code></pre>
<pre><code class="language-unknown">bad</code></pre>
<span class="language-Rust">bad</span><code class="arkhmd-code-copy">bad</code>"#,
        );
        assert_eq!(html.matches("class=").count(), 1);
        assert!(html.contains("class=\"language-JavaScript\""));
    }
}
