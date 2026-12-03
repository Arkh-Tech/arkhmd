//! Validate document text and bound rendering. The legacy IPC is pathless;
//! only native file selection can supply a local image scope.

pub(crate) const MAX_DOCUMENT_BYTES: usize = 2 * 1024 * 1024;
const MAX_RENDERED_BYTES: usize = 16 * 1024 * 1024;

pub(crate) fn validate(name: &str, markdown: &str) -> Result<(), String> {
    let valid_extension = name.rsplit_once('.').is_some_and(|(stem, extension)| {
        !stem.is_empty()
            && (extension.eq_ignore_ascii_case("md") || extension.eq_ignore_ascii_case("markdown"))
    });
    if !valid_extension
        || name.len() > 1024
        || name
            .chars()
            .any(|c| c.is_control() || c == '/' || c == '\\')
    {
        return Err("Selecione um arquivo .md ou .markdown válido.".into());
    }
    if markdown.len() > MAX_DOCUMENT_BYTES {
        return Err("O documento excede o limite de 2 MiB.".into());
    }
    if markdown.contains('\0') {
        return Err("O documento contém dados binários inválidos.".into());
    }
    Ok(())
}

fn render_selected(name: &str, markdown: &str) -> Result<(String, Vec<String>), String> {
    render_selected_with_resources(name, markdown, None, None)
}

pub(crate) fn render_selected_with_resources(
    name: &str,
    markdown: &str,
    images: Option<crate::renderer::local_images::LocalImages>,
    remote: Option<crate::renderer::remote_images::SharedRemoteImages>,
) -> Result<(String, Vec<String>), String> {
    validate(name, markdown)?;
    let markdown = markdown.strip_prefix('\u{feff}').unwrap_or(markdown);
    let (html, urls) = crate::renderer::render_with_resources(markdown, images, remote);
    if html.len() > MAX_RENDERED_BYTES {
        return Err("O conteúdo formatado excede o limite de 16 MiB.".into());
    }
    Ok((html, urls))
}

#[tauri::command]
pub async fn render_document(
    name: String,
    markdown: String,
) -> Result<(String, Vec<String>), String> {
    render_selected(&name, &markdown)
}

#[cfg(test)]
mod tests {
    use super::{MAX_DOCUMENT_BYTES, render_selected, validate};

    #[test]
    fn validates_names_and_content() {
        for name in ["README.md", "Manual.MARKDOWN", "ação.Md"] {
            assert!(validate(name, "# Olá").is_ok());
        }
        for name in [".md", "a.txt", "../a.md", "a\\b.md", "a\n.md"] {
            assert!(validate(name, "# Olá").is_err(), "accepted {name}");
        }
        assert!(validate("a.md", "a\0b").is_err());
        assert!(validate("a.md", "").is_ok());
        assert!(validate("a.md", &"a".repeat(MAX_DOCUMENT_BYTES)).is_ok());
        assert!(validate("a.md", &"é".repeat(MAX_DOCUMENT_BYTES / 2 + 1)).is_err());
    }

    #[test]
    fn external_content_uses_the_existing_sanitizer() {
        let (html, urls) = render_selected(
            "untrusted.md",
            "# OK\n\n<script>alert(1)</script>\n\n<img src=\"file:///etc/passwd\" onerror=\"alert(1)\">\n\n<a href=\"https://example.test\">link</a>",
        )
        .unwrap();
        assert!(html.contains("<h1 id=\"arkhmd-anchor-ok\">OK</h1>"));
        assert_eq!(urls, vec!["https://example.test/".to_owned()]);
        assert!(html.contains("link"));
        assert!(html.contains("href=\"#arkhmd-external-1\""));
        for denied in ["<script", "<img", "onerror=", "href=\"https:", "file://"] {
            assert!(!html.contains(denied), "found {denied}: {html}");
        }
    }
}
