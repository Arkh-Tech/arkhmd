//! Internal document anchors. No external URL or executable content is emitted.
use std::collections::{HashMap, HashSet};

use pulldown_cmark::{Event, Tag, TagEnd};

const PREFIX: &str = "arkhmd-anchor-";
const MAX_ID_BYTES: usize = 600;

fn valid_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= MAX_ID_BYTES
        && value
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '-' | '_'))
}

fn slug(label: &str) -> String {
    let result: String = label
        .trim()
        .chars()
        .flat_map(char::to_lowercase)
        .filter_map(|c| {
            if c.is_whitespace() {
                Some('-')
            } else if c.is_alphanumeric() || matches!(c, '-' | '_') {
                Some(c)
            } else {
                None
            }
        })
        .take(128)
        .collect();
    if result.is_empty() {
        "section".into()
    } else {
        result
    }
}

pub(super) fn assign_heading_ids(events: &mut [Event<'_>]) {
    let mut used = HashSet::new();
    let mut next_suffix: HashMap<String, usize> = HashMap::new();
    let mut index = 0;
    while index < events.len() {
        if !matches!(&events[index], Event::Start(Tag::Heading { .. })) {
            index += 1;
            continue;
        }
        let mut label = String::new();
        let mut end = index + 1;
        while end < events.len() {
            match &events[end] {
                Event::End(TagEnd::Heading(_)) => break,
                Event::Text(text) | Event::Code(text) => label.push_str(text),
                Event::SoftBreak | Event::HardBreak => label.push(' '),
                _ => {}
            }
            end += 1;
        }
        let base = slug(&label);
        let mut id = base.clone();
        let suffix = next_suffix.entry(base.clone()).or_insert(1);
        while !used.insert(id.clone()) {
            id = format!("{base}-{suffix}");
            *suffix += 1;
        }
        if let Event::Start(Tag::Heading { id: heading_id, .. }) = &mut events[index] {
            *heading_id = Some(id.into());
        }
        index = end.saturating_add(1);
    }
}

pub(super) fn scoped_id(value: &str) -> Option<String> {
    valid_id(value).then(|| format!("{PREFIX}{value}"))
}

fn hex(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

/// Decode one percent-encoding layer, then accept only a strict fragment ID.
/// Both the ID and href receive the same namespace to avoid DOM clobbering.
pub(super) fn scoped_href(value: &str) -> Option<String> {
    let fragment = value.strip_prefix('#')?;
    if fragment.len() > MAX_ID_BYTES * 3 {
        return None;
    }
    let mut bytes = fragment.bytes();
    let mut decoded = Vec::with_capacity(fragment.len());
    while let Some(byte) = bytes.next() {
        if byte == b'%' {
            decoded.push(hex(bytes.next()?)? * 16 + hex(bytes.next()?)?);
        } else {
            decoded.push(byte);
        }
    }
    let id = std::str::from_utf8(&decoded).ok()?;
    scoped_id(id).map(|id| format!("#{id}"))
}

#[cfg(test)]
mod tests {
    use super::{scoped_href, scoped_id, slug};

    #[test]
    fn preserves_letters_and_rejects_unsafe_fragments() {
        assert_eq!(slug(" Instalação & **Rust** "), "instalação--rust");
        assert_eq!(scoped_id("app").as_deref(), Some("arkhmd-anchor-app"));
        assert_eq!(
            scoped_href("#instala%C3%A7%C3%A3o").as_deref(),
            Some("#arkhmd-anchor-instalação")
        );
        for value in [
            "#",
            "../file.md",
            "https://example.test/#ok",
            "//example.test",
            "javascript:alert(1)",
            "#%2fetc",
            "#%00",
            "#%23x",
            "#%252f",
            "#%FF",
            "#%",
            "#bad id",
            "#x:y",
            "#x\\y",
            "#x\n",
        ] {
            assert_eq!(scoped_href(value), None, "accepted {value:?}");
        }
    }
}
