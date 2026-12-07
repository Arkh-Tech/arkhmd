use super::remote_images::SharedRemoteImages;
use super::{anchors, external_links::ExternalLinks, local_images::LocalImages};
use ammonia::Builder;
use std::borrow::Cow;
use std::sync::{Arc, Mutex};

/// Only literal, finite CSS tokens are accepted. No CSS parser, URLs, custom
/// properties, escape sequences, functions, positioning or arbitrary colors.
fn safe_style(value: &str) -> Option<String> {
    // At most five distinct properties. Last valid value wins, matching
    // the trusted reader’s existing presentation-class conversion.
    let mut declarations: Vec<(String, String)> = Vec::new();
    for declaration in value.split(';') {
        let Some((property, value)) = declaration.split_once(':') else {
            continue;
        };
        let property = property.trim().to_ascii_lowercase();
        let value = value.trim().to_ascii_lowercase();
        let allowed = match property.as_str() {
            "color" => matches!(value.as_str(), "green" | "red" | "blue" | "gray" | "grey"),
            "text-align" => matches!(value.as_str(), "left" | "center" | "right" | "justify"),
            "font-weight" => matches!(value.as_str(), "normal" | "bold" | "400" | "700"),
            "font-style" => matches!(value.as_str(), "normal" | "italic"),
            "text-decoration" => matches!(value.as_str(), "underline" | "line-through" | "none"),
            _ => false,
        };
        if allowed {
            if let Some(index) = declarations.iter().position(|(key, _)| key == &property) {
                declarations[index].1 = value;
            } else {
                declarations.push((property, value));
            }
        }
    }
    (!declarations.is_empty()).then(|| {
        declarations
            .into_iter()
            .map(|(property, value)| format!("{property}:{value}"))
            .collect::<Vec<_>>()
            .join(";")
    })
}

pub(super) fn sanitize(
    html: &str,
    images: Option<LocalImages>,
    remote: Option<SharedRemoteImages>,
) -> (String, Vec<String>) {
    let tags = [
        "a",
        "abbr",
        "article",
        "aside",
        "b",
        "blockquote",
        "br",
        "caption",
        "code",
        "dd",
        "del",
        "details",
        "div",
        "dl",
        "dt",
        "em",
        "figcaption",
        "figure",
        "h1",
        "h2",
        "h3",
        "h4",
        "h5",
        "h6",
        "hr",
        "i",
        "kbd",
        "li",
        "mark",
        "ol",
        "p",
        "pre",
        "q",
        "s",
        "samp",
        "section",
        "small",
        "span",
        "strong",
        "sub",
        "summary",
        "sup",
        "table",
        "tbody",
        "td",
        "th",
        "thead",
        "tfoot",
        "tr",
        "u",
        "ul",
        "var",
    ];
    let images = images.map(Mutex::new);
    let links = Arc::new(Mutex::new(ExternalLinks::default()));
    let collected = Arc::clone(&links);
    let mut builder = Builder::empty();
    builder.tags(tags.into_iter().collect());
    // A pathless render (including the bundled example) has no image scope.
    if images.is_some() || remote.is_some() {
        builder.add_tags(&["img"]);
    }
    builder
        .clean_content_tags(
            [
                "script", "style", "iframe", "object", "embed", "svg", "math", "template", "form",
                "noscript",
            ]
            .into_iter()
            .collect(),
        )
        .tag_attributes(Default::default())
        .add_tag_attributes("img", &["src", "alt", "width", "height"])
        .generic_attributes(["style", "title"].into_iter().collect())
        .add_tag_attributes("a", &["href", "id"])
        .add_tag_attributes("span", &["class"])
        .add_tag_attributes("blockquote", &["class"])
        .add_tag_attributes("p", &["class"])
        .add_tag_attributes("code", &["class"])
        .add_tag_attributes("h1", &["id"])
        .add_tag_attributes("h2", &["id"])
        .add_tag_attributes("h3", &["id"])
        .add_tag_attributes("h4", &["id"])
        .add_tag_attributes("h5", &["id"])
        .add_tag_attributes("h6", &["id"])
        .add_tag_attributes("details", &["open"])
        .add_tag_attributes("ol", &["start"])
        .add_tag_attributes("td", &["colspan", "rowspan"])
        .add_tag_attributes("th", &["colspan", "rowspan"])
        .url_schemes(["http", "https"].into_iter().collect())
        // Input schemes stay HTTP(S) only. Every href is rewritten to a fragment;
        // every img src is replaced by Rust-generated raster data or removed.
        .url_relative(ammonia::UrlRelative::PassThrough)
        .strip_comments(true)
        .link_rel(None)
        .attribute_filter(move |tag, attribute, value| match attribute {
            "href" if tag == "a" => anchors::scoped_href(value)
                .or_else(|| collected.lock().ok()?.reference(value))
                .map(Cow::Owned),
            "src" if tag == "img" => images
                .as_ref()
                .and_then(|images| images.lock().ok()?.resolve(value))
                .or_else(|| remote.as_ref()?.lock().ok()?.resolve(value))
                .map(Cow::Owned),
            "alt" if tag == "img" => Some(Cow::Borrowed(value)),
            "width" | "height" if tag == "img" => value
                .parse::<u16>()
                .ok()
                .filter(|n| (1..=4096).contains(n))
                .map(|n| Cow::Owned(n.to_string())),
            "id" => anchors::scoped_id(value).map(Cow::Owned),
            "style" => safe_style(value).map(Cow::Owned),
            "class" if super::alerts::allowed_class(tag, value) => Some(Cow::Borrowed(value)),
            "class" if tag == "span" && super::highlight::allowed_class(value) => {
                Some(Cow::Borrowed(value))
            }
            "class" if tag == "code" => value
                .strip_prefix("language-")
                .and_then(super::highlight::language_class)
                .map(Cow::Borrowed),
            "colspan" | "rowspan" => value
                .parse::<u8>()
                .ok()
                .filter(|n| (1..=50).contains(n))
                .map(|n| Cow::Owned(n.to_string())),
            "start" => value.parse::<i32>().ok().map(|n| Cow::Owned(n.to_string())),
            "open" => Some(Cow::Borrowed("")),
            "title" => Some(Cow::Borrowed(value)),
            _ => None,
        });
    let mut output = builder.clean(html).to_string();
    let urls = if let Ok(links) = links.lock() {
        links.append_catalog(&mut output);
        links.urls()
    } else {
        Vec::new()
    };
    (output, urls)
}

#[cfg(test)]
mod tests {
    use super::safe_style;

    #[test]
    fn repeated_style_properties_have_bounded_output_and_last_safe_value() {
        let mut input = "color:red;text-align:left;".repeat(10_000);
        input.push_str("color:green;text-align:right;color:var(--x);font-weight:bold;font-style:italic;text-decoration:underline");
        assert_eq!(
            safe_style(&input).as_deref(),
            Some(
                "color:green;text-align:right;font-weight:bold;font-style:italic;text-decoration:underline"
            )
        );
    }

    #[test]
    fn rejects_css_functions_and_escapes() {
        assert_eq!(safe_style("color:var(--x);background:url(x)"), None);
        assert_eq!(safe_style(r"color:gr\65 en;position:fixed"), None);
        assert_eq!(safe_style("color:green!important"), None);
        assert_eq!(
            safe_style(" COLOR : Green ; text-align:center ; background:red "),
            Some("color:green;text-align:center".into())
        );
    }
}

#[cfg(test)]
mod rendering_review_tests {
    use super::super::render;

    #[test]
    fn combined_markdown_preserves_inert_content_and_rejects_active_markup() {
        let source = include_str!("../../examples/rendering-review.md");
        let (html, urls) = render(source);
        for expected in [
            "class=\"markdown-alert-note\"",
            "class=\"markdown-alert-tip\"",
            "class=\"markdown-alert-important\"",
            "class=\"markdown-alert-warning\"",
            "class=\"markdown-alert-caution\"",
            "class=\"language-Rust\"",
            "class=\"syntax-keyword\"",
            "class=\"language-PlainText\"",
            "href=\"#arkhmd-anchor-navegação\"",
            "<caption>Contraste em diferentes superfícies</caption>",
            "colspan=\"3\"",
            "<details>",
            "☑",
            "☐",
            "café 🐈",
            "&lt;tag&gt;&amp;",
            "style=\"color:green\"",
            "Texto sem controle privilegiado.",
            "Link inativo",
        ] {
            assert!(html.contains(expected), "missing {expected}: {html}");
        }
        for denied in [
            "<script",
            "class=\"arkhmd-code-copy\"",
            "href=\"javascript:",
            "position:fixed",
            "background:url",
            "example.invalid",
        ] {
            assert!(!html.contains(denied), "found {denied}: {html}");
        }
        assert!(urls.is_empty());
    }

    #[test]
    fn rejects_privileged_classes_and_active_attributes_in_rich_html() {
        let (html, urls) = render(
            r##"<table><tr><td colspan="51" rowspan="0" style="text-align:right;position:fixed">x</td></tr></table>
<details open onclick="alert(1)"><summary>Safe</summary><p class="markdown-alert-title arkhmd-search-hit">text</p></details>
<pre><code class="language-rust arkhmd-code-copy">x</code></pre>
<span class="syntax-keyword arkhmd-search-current">x</span>
<a href="#arkhmd-external-1">fragment</a><iframe src="https://example.invalid/"></iframe>"##,
        );
        assert!(html.contains("style=\"text-align:right\""));
        assert!(html.contains("<summary>Safe</summary>"));
        assert!(html.contains("href=\"#arkhmd-anchor-arkhmd-external-1\""));
        for denied in [
            "class=",
            "colspan=",
            "rowspan=",
            "onclick=",
            "position:",
            "<iframe",
            "example.invalid",
        ] {
            assert!(!html.contains(denied), "found {denied}: {html}");
        }
        assert!(urls.is_empty());
    }
}

#[cfg(test)]
mod security_review_tests {
    use super::super::render;

    #[test]
    fn review_fixture_keeps_only_inert_markup_and_scoped_destinations() {
        let (html, urls) = render(include_str!("../../examples/security-review.md"));
        for expected in [
            "<strong>formatação segura</strong>",
            "style=\"color:green;text-align:right\"",
            "id=\"arkhmd-anchor-markdown-content\"",
            "href=\"#arkhmd-anchor-arkhmd-external-1\"",
            "href=\"#arkhmd-external-1\"",
            "<summary>Detalhes seguros</summary>",
            "&lt;script&gt;literal no código&lt;/script&gt;",
        ] {
            assert!(html.contains(expected), "missing {expected}: {html}");
        }
        for denied in [
            "<script",
            "<style",
            "<iframe",
            "<form",
            "<input",
            "<svg",
            "<math",
            "<template",
            "<link",
            "<meta",
            "<base",
            "onclick=",
            "target=",
            "ping=",
            "class=\"arkhmd-code-copy\"",
            "id=\"markdown-content\"",
            "position:fixed",
            "background:url",
            "href=\"javascript:",
            "href=\"https:",
            "src=\"",
        ] {
            assert!(!html.contains(denied), "found {denied}: {html}");
        }
        assert_eq!(urls, vec!["https://example.invalid/confirmed?a=1&b=2"]);
    }
}
