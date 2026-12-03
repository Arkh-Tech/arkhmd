//! The main WebView and its scriptless reader may only load app pages.
use tauri::Url;

pub fn allowed(url: &Url, dev_url: Option<&Url>) -> bool {
    if !matches!(url.path(), "/" | "/index.html" | "/viewer.html")
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return false;
    }
    let embedded = url.port().is_none()
        && matches!(
            (url.scheme(), url.host_str()),
            ("tauri", Some("localhost")) | ("http" | "https", Some("tauri.localhost"))
        );
    embedded
        || dev_url.is_some_and(|dev| {
            matches!(url.scheme(), "http" | "https") && url.origin() == dev.origin()
        })
}

#[cfg(test)]
mod tests {
    use super::allowed;
    use tauri::Url;

    #[test]
    fn allows_app_pages_and_rejects_external_navigation() {
        let dev = Url::parse("http://localhost:1420").unwrap();
        for url in [
            "tauri://localhost/",
            "tauri://localhost/viewer.html",
            "http://tauri.localhost/index.html",
            "http://localhost:1420/viewer.html",
        ] {
            assert!(allowed(&Url::parse(url).unwrap(), Some(&dev)), "{url}");
        }
        for url in [
            "file:///tmp/readme.md",
            "https://example.test/index.html",
            "http://localhost:1421/index.html",
            "tauri://localhost/other.html",
            "http://tauri.localhost:8080/index.html",
            "https://tauri.localhost.example.test/",
        ] {
            assert!(!allowed(&Url::parse(url).unwrap(), Some(&dev)), "{url}");
        }
        assert!(!allowed(&dev, None));
    }
}
