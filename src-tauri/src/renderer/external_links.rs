//! Inert external destinations. The viewer never navigates to these URLs.
use std::fmt::Write;
use tauri::Url;

const MAX_URL_BYTES: usize = 2048;
const MAX_LINKS: usize = 128;

pub(crate) fn validated_url(value: &str) -> Option<String> {
    if value.len() > MAX_URL_BYTES
        || value
            .chars()
            .any(|c| c.is_control() || c.is_whitespace() || c == '\\')
    {
        return None;
    }
    let (scheme, rest) = value.split_once("://")?;
    if !scheme.eq_ignore_ascii_case("https") && !scheme.eq_ignore_ascii_case("http") {
        return None;
    }
    let authority = rest.split(['/', '?', '#']).next()?;
    if authority.is_empty() || authority.contains('@') {
        return None;
    }
    let url = Url::parse(value).ok()?;
    if !matches!(url.scheme(), "http" | "https")
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.as_str().len() > MAX_URL_BYTES
    {
        return None;
    }
    Some(url.to_string())
}

#[derive(Default)]
pub(super) struct ExternalLinks {
    urls: Vec<String>,
}

impl ExternalLinks {
    pub(super) fn reference(&mut self, value: &str) -> Option<String> {
        let url = validated_url(value)?;
        let index = if let Some(index) = self.urls.iter().position(|item| item == &url) {
            index
        } else {
            if self.urls.len() >= MAX_LINKS {
                return None;
            }
            let index = self.urls.len();
            self.urls.push(url);
            index
        };
        Some(format!("#arkhmd-external-{}", index + 1))
    }

    pub(super) fn urls(&self) -> Vec<String> {
        self.urls.clone()
    }

    /// Generated after sanitization: fixed tags, numeric IDs and escaped text only.
    /// User input cannot supply IDs in this namespace (the sanitizer scopes them).
    pub(super) fn append_catalog(&self, html: &mut String) {
        if self.urls.is_empty() {
            return;
        }
        html.push_str("<section class=\"external-links\"><p><strong>Destinos externos</strong></p><p>Ative um link do documento para confirmar a abertura no navegador. Se a confirmação por link estiver indisponível, copie o endereço. O ArkhMD não acessa esses endereços automaticamente.</p><ol>");
        for (index, url) in self.urls.iter().enumerate() {
            // String writes cannot fail. The URL is text, never an href or src.
            let _ = write!(html, "<li id=\"arkhmd-external-{}\"><code>", index + 1);
            for c in url.chars() {
                match c {
                    '&' => html.push_str("&amp;"),
                    '<' => html.push_str("&lt;"),
                    '>' => html.push_str("&gt;"),
                    _ => html.push(c),
                }
            }
            html.push_str("</code></li>");
        }
        html.push_str("</ol></section>");
    }
}

#[cfg(test)]
mod tests {
    use super::{ExternalLinks, MAX_LINKS, validated_url};

    #[test]
    fn only_absolute_web_urls_without_credentials() {
        for value in [
            "https://example.test/path?q=a&b=c#part",
            "http://example.test/",
        ] {
            assert!(validated_url(value).is_some(), "rejected {value}");
        }
        for value in [
            "javascript:alert(1)",
            "file:///tmp/file",
            "data:text/html,x",
            "mailto:a@b.test",
            "//example.test",
            "../README.md",
            "https:///example.test",
            "https://user@host.test",
            "https://@host.test",
            "https://user:secret@host.test",
            "https://",
            "https://host.test\\x",
            "https://host.test/a\nb",
            " https://host.test",
            "https://host.test/a b",
        ] {
            assert!(validated_url(value).is_none(), "accepted {value:?}");
        }
        assert!(validated_url(&format!("https://example.test/{}", "a".repeat(2048))).is_none());
    }

    #[test]
    fn catalog_is_bounded_deduplicated_and_escaped() {
        let mut links = ExternalLinks::default();
        assert_eq!(
            links.reference("https://example.test/?a=1&b=2").as_deref(),
            Some("#arkhmd-external-1")
        );
        assert_eq!(
            links.reference("https://example.test/?a=1&b=2").as_deref(),
            Some("#arkhmd-external-1")
        );
        for i in 1..MAX_LINKS {
            assert!(
                links
                    .reference(&format!("https://example.test/{i}"))
                    .is_some()
            );
        }
        assert!(links.reference("https://other.test/").is_none());
        let mut html = String::new();
        links.append_catalog(&mut html);
        assert_eq!(html.matches("<li id=").count(), MAX_LINKS);
        assert!(html.contains("?a=1&amp;b=2"));
        assert!(!html.contains("href="));
        assert!(!html.contains("src="));
    }
}
