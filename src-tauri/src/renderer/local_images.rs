//! Bounded raster resources from a natively selected document's directory.
use std::{
    fs::File,
    io::Read,
    path::{Component, Path, PathBuf},
};

const MAX_IMAGE_BYTES: usize = 2 * 1024 * 1024;
const MAX_TOTAL_BYTES: usize = 6 * 1024 * 1024;
const MAX_REFERENCES: usize = 32;
const MAX_PIXELS: u64 = 16_000_000;
const MAX_TOTAL_PIXELS: u64 = 40_000_000;
const MAX_SIDE: u32 = 8192;

pub(crate) struct LocalImages {
    root: PathBuf,
    confirm: Option<Box<dyn FnOnce() -> bool + Send>>,
    allowed: bool,
    references: usize,
    bytes: usize,
    pixels: u64,
}

impl LocalImages {
    pub(crate) fn new(root: PathBuf, confirm: impl FnOnce() -> bool + Send + 'static) -> Self {
        Self {
            root,
            confirm: Some(Box::new(confirm)),
            allowed: false,
            references: 0,
            bytes: 0,
            pixels: 0,
        }
    }

    pub(super) fn resolve(&mut self, source: &str) -> Option<String> {
        let relative = relative_image(source)?;
        if self.references >= MAX_REFERENCES {
            return None;
        }
        self.references += 1;
        if let Some(confirm) = self.confirm.take() {
            self.allowed = confirm();
        }
        if !self.allowed {
            return None;
        }
        let budget = MAX_IMAGE_BYTES.min(MAX_TOTAL_BYTES.saturating_sub(self.bytes));
        if budget == 0 {
            return None;
        }
        let file = scoped_file(&self.root, &relative)?;
        if file.metadata().ok()?.len() > budget as u64 {
            return None;
        }
        let mut bytes = Vec::new();
        file.take(budget as u64 + 1).read_to_end(&mut bytes).ok()?;
        // Count invalid headers too, and count repeats: output embeds each image.
        self.bytes = self.bytes.saturating_add(bytes.len());
        if bytes.len() > budget {
            return None;
        }
        let (mime, pixels) = raster_mime(&relative, &bytes)?;
        if self.pixels + pixels > MAX_TOTAL_PIXELS {
            return None;
        }
        self.pixels += pixels;
        Some(format!("data:{mime};base64,{}", base64(&bytes)))
    }
}

fn relative_image(source: &str) -> Option<PathBuf> {
    if source.is_empty() || source.len() > 2048 || source.trim() != source {
        return None;
    }
    let mut input = source.bytes();
    let mut decoded = Vec::with_capacity(source.len());
    while let Some(byte) = input.next() {
        if byte == b'%' {
            let high = char::from(input.next()?).to_digit(16)?;
            let low = char::from(input.next()?).to_digit(16)?;
            let value = (high * 16 + low) as u8;
            // Encoded path separators must not change the scope.
            if matches!(value, b'/' | b'\\') {
                return None;
            }
            decoded.push(value);
        } else {
            decoded.push(byte);
        }
    }
    let text = std::str::from_utf8(&decoded).ok()?;
    let text = text.strip_prefix("./").unwrap_or(text);
    if text.chars().any(|c| {
        c.is_control()
            || matches!(
                c,
                '\\' | ':' | '%' | '?' | '#' | '<' | '>' | '"' | '|' | '*'
            )
    }) {
        return None;
    }
    let mut path = PathBuf::new();
    for part in text.split('/') {
        if part.is_empty() || part.starts_with('.') || part.ends_with(['.', ' ']) {
            return None;
        }
        // Reject Windows device names even on Unix for portable behavior.
        let stem = part.split('.').next()?.trim_end().to_ascii_uppercase();
        if matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
            || ["COM", "LPT"].iter().any(|prefix| {
                stem.strip_prefix(*prefix).is_some_and(|n| {
                    matches!(
                        n,
                        "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
                    )
                })
            })
        {
            return None;
        }
        path.push(part);
    }
    if !path
        .components()
        .all(|part| matches!(part, Component::Normal(_)))
    {
        return None;
    }
    match path.extension()?.to_str()?.to_ascii_lowercase().as_str() {
        "png" | "jpg" | "jpeg" | "gif" | "webp" => Some(path),
        _ => None,
    }
}

fn scoped_file(root: &Path, relative: &Path) -> Option<File> {
    // Check each component, not only the final image. Canonical containment is
    // an additional check, not a race-proof OS sandbox against local changes.
    let mut current = root.to_path_buf();
    let mut parts = relative.components().peekable();
    while let Some(component) = parts.next() {
        let Component::Normal(part) = component else {
            return None;
        };
        current.push(part);
        let metadata = current.symlink_metadata().ok()?;
        let expected_type = if parts.peek().is_some() {
            metadata.is_dir()
        } else {
            metadata.is_file()
        };
        if metadata.file_type().is_symlink() || !expected_type {
            return None;
        }
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            // Includes junctions and other reparse points.
            if metadata.file_attributes() & 0x400 != 0 {
                return None;
            }
        }
    }
    let canonical = current.canonicalize().ok()?;
    if !canonical.starts_with(root) || canonical == root {
        return None;
    }
    let file = File::open(canonical).ok()?;
    file.metadata().ok()?.is_file().then_some(file)
}

fn pixels_ok(width: u32, height: u32) -> bool {
    (1..=MAX_SIDE).contains(&width)
        && (1..=MAX_SIDE).contains(&height)
        && u64::from(width) * u64::from(height) <= MAX_PIXELS
}

fn jpeg_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    if !bytes.starts_with(&[0xff, 0xd8]) {
        return None;
    }
    let mut pos = 2;
    while bytes.get(pos) == Some(&0xff) {
        while bytes.get(pos) == Some(&0xff) {
            pos += 1;
        }
        let marker = *bytes.get(pos)?;
        pos += 1;
        if matches!(marker, 0x00 | 0x01 | 0xd0..=0xd9 | 0xda) {
            return None;
        }
        let length = usize::from(u16::from_be_bytes(
            bytes.get(pos..pos + 2)?.try_into().ok()?,
        ));
        if length < 2 {
            return None;
        }
        let segment = bytes.get(pos..pos + length)?;
        if matches!(marker, 0xc0..=0xc3 | 0xc5..=0xc7 | 0xc9..=0xcb | 0xcd..=0xcf) {
            let height = u16::from_be_bytes(segment.get(3..5)?.try_into().ok()?);
            let width = u16::from_be_bytes(segment.get(5..7)?.try_into().ok()?);
            return Some((u32::from(width), u32::from(height)));
        }
        pos += length;
    }
    None
}

fn webp_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.get(..4)? != b"RIFF" || bytes.get(8..12)? != b"WEBP" {
        return None;
    }
    let declared = u32::from_le_bytes(bytes.get(4..8)?.try_into().ok()?) as usize;
    if declared != bytes.len().checked_sub(8)? {
        return None;
    }
    let length = u32::from_le_bytes(bytes.get(16..20)?.try_into().ok()?) as usize;
    let chunk = bytes.get(20..20usize.checked_add(length)?)?;
    match bytes.get(12..16)? {
        b"VP8X" => {
            // Animated WebP is deferred until frame budgets can be enforced.
            if chunk.len() != 10 || chunk[0] & 0x02 != 0 {
                return None;
            }
            let width = u32::from_le_bytes([chunk[4], chunk[5], chunk[6], 0]) + 1;
            let height = u32::from_le_bytes([chunk[7], chunk[8], chunk[9], 0]) + 1;
            Some((width, height))
        }
        b"VP8L" if chunk.first() == Some(&0x2f) => {
            let bits = u32::from_le_bytes(chunk.get(1..5)?.try_into().ok()?);
            Some(((bits & 0x3fff) + 1, ((bits >> 14) & 0x3fff) + 1))
        }
        b"VP8 " if chunk.get(3..6)? == [0x9d, 0x01, 0x2a] => {
            let width = u16::from_le_bytes(chunk.get(6..8)?.try_into().ok()?) & 0x3fff;
            let height = u16::from_le_bytes(chunk.get(8..10)?.try_into().ok()?) & 0x3fff;
            Some((u32::from(width), u32::from(height)))
        }
        _ => None,
    }
}

pub(super) fn raster_mime(path: &Path, bytes: &[u8]) -> Option<(&'static str, u64)> {
    let extension = path.extension()?.to_str()?.to_ascii_lowercase();
    let (mime, (width, height)) = match extension.as_str() {
        "png" if bytes.starts_with(b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR") => (
            "image/png",
            (
                u32::from_be_bytes(bytes.get(16..20)?.try_into().ok()?),
                u32::from_be_bytes(bytes.get(20..24)?.try_into().ok()?),
            ),
        ),
        "jpg" | "jpeg" => ("image/jpeg", jpeg_dimensions(bytes)?),
        "gif" if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") => (
            "image/gif",
            (
                u32::from(u16::from_le_bytes(bytes.get(6..8)?.try_into().ok()?)),
                u32::from(u16::from_le_bytes(bytes.get(8..10)?.try_into().ok()?)),
            ),
        ),
        "webp" => ("image/webp", webp_dimensions(bytes)?),
        _ => return None,
    };
    pixels_ok(width, height).then_some((mime, u64::from(width) * u64::from(height)))
}

pub(super) fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut output = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let a = chunk[0];
        let b = chunk.get(1).copied().unwrap_or(0);
        let c = chunk.get(2).copied().unwrap_or(0);
        output.push(char::from(ALPHABET[usize::from(a >> 2)]));
        output.push(char::from(ALPHABET[usize::from((a & 3) << 4 | b >> 4)]));
        output.push(if chunk.len() > 1 {
            char::from(ALPHABET[usize::from((b & 15) << 2 | c >> 6)])
        } else {
            '='
        });
        output.push(if chunk.len() > 2 {
            char::from(ALPHABET[usize::from(c & 63)])
        } else {
            '='
        });
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restricts_relative_paths() {
        assert_eq!(
            relative_image("./assets/ação%20verde.PNG"),
            Some(PathBuf::from("assets/ação verde.PNG"))
        );
        for bad in [
            "../a.png",
            "%2e%2e/a.png",
            "/tmp/a.png",
            "//host/a.png",
            "https://x/a.png",
            "data:image/png;base64,x",
            "C:/a.png",
            "a\\b.png",
            "a%2fb.png",
            "a%2520b.png",
            "a.png?x",
            "a.png#x",
            "a.svg",
            "a/../b.png",
            "a/.hidden.png",
            "NUL.png",
            "a.png:stream",
            "a//b.png",
        ] {
            assert!(relative_image(bad).is_none(), "accepted {bad}");
        }
    }

    #[test]
    fn checks_raster_headers_and_dimensions() {
        let png = include_bytes!("../../examples/images/arkh-sample.png");
        assert_eq!(
            raster_mime(Path::new("a.png"), png),
            Some(("image/png", 320 * 180))
        );
        assert_eq!(raster_mime(Path::new("a.jpg"), png), None);
        assert_eq!(raster_mime(Path::new("a.png"), b"<svg/>"), None);
        let mut large = png.to_vec();
        large[16..20].copy_from_slice(&u32::MAX.to_be_bytes());
        assert_eq!(raster_mime(Path::new("a.png"), &large), None);
        let gif = include_bytes!("../../examples/images/arkh-sample.gif");
        assert_eq!(
            raster_mime(Path::new("a.gif"), gif),
            Some(("image/gif", 320 * 180))
        );
        let jpeg = include_bytes!("../../examples/images/arkh-sample.jpg");
        assert_eq!(
            raster_mime(Path::new("a.jpg"), jpeg),
            Some(("image/jpeg", 320 * 180))
        );
        let webp = include_bytes!("../../examples/images/arkh-sample.webp");
        assert_eq!(
            raster_mime(Path::new("a.webp"), webp),
            Some(("image/webp", 320 * 180))
        );
    }

    #[test]
    fn encodes_bytes_without_html_or_js_characters() {
        for (input, output) in [
            (b"".as_slice(), ""),
            (b"f", "Zg=="),
            (b"fo", "Zm8="),
            (b"foo", "Zm9v"),
            (&[255, 255, 255], "////"),
        ] {
            assert_eq!(base64(input), output);
        }
    }

    #[test]
    fn requires_permission_and_counts_repeated_resources() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("examples")
            .canonicalize()
            .unwrap();
        use std::sync::{
            Arc,
            atomic::{AtomicUsize, Ordering},
        };
        let calls = Arc::new(AtomicUsize::new(0));
        let counted = Arc::clone(&calls);
        let mut denied = LocalImages::new(root.clone(), move || {
            counted.fetch_add(1, Ordering::Relaxed);
            false
        });
        assert!(denied.resolve("../blocked.png").is_none());
        assert_eq!(calls.load(Ordering::Relaxed), 0);
        assert!(denied.resolve("images/arkh-sample.png").is_none());
        assert!(denied.resolve("images/arkh-sample.jpg").is_none());
        assert_eq!(calls.load(Ordering::Relaxed), 1);
        assert_eq!(denied.bytes, 0);
        let mut allowed = LocalImages::new(root, || true);
        assert!(
            allowed
                .resolve("images/arkh-sample.png")
                .unwrap()
                .starts_with("data:image/png;base64,")
        );
        assert!(allowed.resolve("images/missing.png").is_none());
        for _ in 2..MAX_REFERENCES {
            assert!(allowed.resolve("images/arkh-sample.png").is_some());
        }
        assert!(allowed.resolve("images/arkh-sample.png").is_none());
    }

    #[test]
    fn enforces_byte_and_pixel_budgets() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("examples")
            .canonicalize()
            .unwrap();
        let mut limited = LocalImages::new(root, || true);
        limited.bytes = MAX_TOTAL_BYTES - 1;
        assert!(limited.resolve("images/arkh-sample.png").is_none());
        limited.bytes = 0;
        limited.pixels = MAX_TOTAL_PIXELS - 1;
        assert!(limited.resolve("images/arkh-sample.png").is_none());
    }

    #[cfg(unix)]
    #[test]
    fn blocks_symlink_file_and_directory() {
        use std::{
            fs,
            os::unix::fs::symlink,
            time::{SystemTime, UNIX_EPOCH},
        };
        let root = std::env::temp_dir().join(format!(
            "arkhmd-images-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&root).unwrap();
        let root = root.canonicalize().unwrap();
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/images");
        symlink(source.join("arkh-sample.png"), root.join("file.png")).unwrap();
        symlink(source, root.join("linked")).unwrap();
        let mut images = LocalImages::new(root.clone(), || true);
        let blocked_file = images.resolve("file.png").is_none();
        let blocked_dir = images.resolve("linked/arkh-sample.png").is_none();
        fs::remove_dir_all(root).unwrap();
        assert!(blocked_file && blocked_dir);
    }
}
