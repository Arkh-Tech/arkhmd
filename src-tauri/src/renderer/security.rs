use super::remote_images::SharedRemoteImages;
use super::{anchors, external_links::ExternalLinks, local_images::LocalImages};
use ammonia::Builder;
use std::borrow::Cow;
use std::sync::{Arc, Mutex};

/// Only literal, finite CSS tokens are accepted. No CSS parser, URLs, custom
/// properties, escape sequences, functions, positioning or arbitrary colors.
fn safe_style(value: &str) -> Option<String> {
    let mut declarations = Vec::new();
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
            declarations.push(format!("{property}:{value}"));
        }
    }
    (!declarations.is_empty()).then(|| declarations.join(";"))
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
