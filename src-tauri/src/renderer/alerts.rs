//! GitHub-style alert presentation using the parser's typed blockquote events.
use pulldown_cmark::{BlockQuoteKind, Event, Tag, TagEnd};

/// Only constant HTML is introduced; all document content remains in the
/// original parser event stream and goes through the same sanitizer.
pub(super) fn decorate(event: Event<'_>) -> Event<'_> {
    match event {
        Event::Start(Tag::BlockQuote(Some(kind))) => Event::Html(
            match kind {
                BlockQuoteKind::Note => {
                    "<blockquote class=\"markdown-alert-note\"><p class=\"markdown-alert-title\">NOTE</p>\n"
                }
                BlockQuoteKind::Tip => {
                    "<blockquote class=\"markdown-alert-tip\"><p class=\"markdown-alert-title\">TIP</p>\n"
                }
                BlockQuoteKind::Important => {
                    "<blockquote class=\"markdown-alert-important\"><p class=\"markdown-alert-title\">IMPORTANT</p>\n"
                }
                BlockQuoteKind::Warning => {
                    "<blockquote class=\"markdown-alert-warning\"><p class=\"markdown-alert-title\">WARNING</p>\n"
                }
                BlockQuoteKind::Caution => {
                    "<blockquote class=\"markdown-alert-caution\"><p class=\"markdown-alert-title\">CAUTION</p>\n"
                }
            }
            .into(),
        ),
        Event::End(TagEnd::BlockQuote(Some(_))) => Event::Html("</blockquote>\n".into()),
        other => other,
    }
}

pub(super) fn allowed_class(tag: &str, value: &str) -> bool {
    matches!(
        (tag, value),
        (
            "blockquote",
            "markdown-alert-note"
                | "markdown-alert-tip"
                | "markdown-alert-important"
                | "markdown-alert-warning"
                | "markdown-alert-caution"
        ) | ("p", "markdown-alert-title")
    )
}

#[cfg(test)]
mod tests {
    use super::super::render;

    #[test]
    fn renders_all_five_typed_alerts_with_labels() {
        for (kind, label) in [
            ("note", "NOTE"),
            ("tip", "TIP"),
            ("important", "IMPORTANT"),
            ("warning", "WARNING"),
            ("caution", "CAUTION"),
        ] {
            let (html, urls) = render(&format!("> [!{label}]\n> **Mensagem** com `código`.\n"));
            assert!(
                html.contains(&format!("<blockquote class=\"markdown-alert-{kind}\">")),
                "{html}"
            );
            assert!(
                html.contains(&format!("<p class=\"markdown-alert-title\">{label}</p>")),
                "{html}"
            );
            assert!(
                html.contains("<strong>Mensagem</strong> com <code>código</code>."),
                "{html}"
            );
            assert!(!html.contains(&format!("[!{label}]")), "{html}");
            assert!(urls.is_empty());
        }
    }

    #[test]
    fn ordinary_quotes_and_literal_markers_are_not_alerts() {
        let (html, _) = render(
            "> Citação normal\n\n> [!UNKNOWN]\n> Texto\n\n`[!TIP]`\n\n```text\n> [!NOTE]\n```",
        );
        assert!(!html.contains("markdown-alert-"), "{html}");
        assert!(html.contains("<blockquote>"));
        assert!(html.contains("[!UNKNOWN]"));
        assert!(html.contains("<code>[!TIP]</code>"));
        assert!(html.contains("&gt; [!NOTE]"));
    }

    #[test]
    fn alert_content_preserves_paragraphs_lists_code_and_link_policy() {
        let (html, urls) = render(
            "> [!TIP]\n> Primeiro parágrafo.\n>\n> - Item\n> - Outro\n>\n> ```text\n> <script>literal</script>\n> ```\n>\n> [Site](https://example.test/)\n\nFora do alerta.",
        );
        assert!(html.contains("<p>Primeiro parágrafo.</p>"), "{html}");
        assert!(html.contains("<li>Item</li>"), "{html}");
        assert!(
            html.contains("&lt;script&gt;literal&lt;/script&gt;"),
            "{html}"
        );
        assert!(html.contains("href=\"#arkhmd-external-1\""), "{html}");
        assert!(html.contains("Fora do alerta.</p>"), "{html}");
        assert!(html.find("</blockquote>").unwrap() < html.find("Fora do alerta.").unwrap());
        assert!(!html.contains("<script"));
        assert_eq!(urls, vec!["https://example.test/".to_owned()]);
    }

    #[test]
    fn accepts_only_inert_alert_classes_on_the_expected_tags() {
        let (html, urls) = render(
            r#"<blockquote class="markdown-alert-note" onclick="alert(1)"><p class="markdown-alert-title">Note</p><script>bad()</script><img src="https://evil.test/x"></blockquote>
<blockquote class="markdown-alert-note arkhmd-code-copy">mixed</blockquote>
<blockquote class="markdown-alert-other">unknown</blockquote>
<div class="markdown-alert-note">wrong tag</div>
<p class="markdown-alert-warning">wrong title</p>
<p class="markdown-alert-title arkhmd-search-hit">mixed title</p>"#,
        );
        assert_eq!(html.matches("class=").count(), 2, "{html}");
        assert!(html.contains("class=\"markdown-alert-note\""));
        assert!(html.contains("class=\"markdown-alert-title\""));
        for forbidden in [
            "onclick",
            "<script",
            "<img",
            "arkhmd-",
            "evil.test",
            "bad()",
        ] {
            assert!(!html.contains(forbidden), "{forbidden}: {html}");
        }
        assert!(urls.is_empty());
    }
}
