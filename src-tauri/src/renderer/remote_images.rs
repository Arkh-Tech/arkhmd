//! Native-only remote raster images. Discovery never performs DNS or HTTP.
use std::{
    collections::HashMap,
    io::Read,
    net::{IpAddr, Ipv4Addr, SocketAddr, ToSocketAddrs},
    path::Path,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    time::{Duration, Instant},
};
use tauri::Url;
use tauri_plugin_http::reqwest::{blocking::Client, header, redirect};

use super::{
    external_links::validated_url,
    local_images::{base64, raster_mime},
};

const MAX_REFERENCES: usize = 8;
const MAX_IMAGE_BYTES: usize = 2 * 1024 * 1024;
const MAX_TOTAL_BYTES: usize = 3 * 1024 * 1024;
const MAX_TOTAL_PIXELS: u64 = 20_000_000;
const NETWORK_BUDGET: Duration = Duration::from_secs(20);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(5);
static DNS_BUSY: AtomicBool = AtomicBool::new(false);

pub(crate) type SharedRemoteImages = Arc<Mutex<RemoteImages>>;

#[derive(Default)]
pub(crate) struct RemoteImages {
    urls: Vec<Url>,
    loaded: Option<HashMap<Url, Raster>>,
    // Output limits apply to every embedded occurrence, including duplicates.
    references: usize,
    bytes: usize,
    pixels: u64,
}

impl RemoteImages {
    pub(crate) fn domains(&self) -> Vec<String> {
        let mut domains: Vec<String> = self
            .urls
            .iter()
            .filter_map(|url| url.domain().map(str::to_owned))
            .collect();
        domains.sort_unstable();
        domains.dedup();
        domains
    }

    pub(crate) fn authorize(&mut self) {
        // The native caller invokes this only after consent and on its worker.
        // Fetch each distinct approved source once, before the final render.
        let deadline = Instant::now() + NETWORK_BUDGET;
        let mut consumed = 0usize;
        let mut loaded = HashMap::new();
        for url in &self.urls {
            let budget = MAX_IMAGE_BYTES.min(MAX_TOTAL_BYTES.saturating_sub(consumed));
            if budget == 0 || deadline <= Instant::now() {
                break;
            }
            let Some((kind, bytes)) = download(url, budget, deadline, &mut consumed) else {
                continue;
            };
            let Some((mime, pixels)) = raster_mime(Path::new(kind), &bytes) else {
                continue;
            };
            loaded.insert(
                url.clone(),
                Raster {
                    data: format!("data:{mime};base64,{}", base64(&bytes)),
                    bytes: bytes.len(),
                    pixels,
                },
            );
        }
        self.loaded = Some(loaded);
    }

    pub(super) fn resolve(&mut self, source: &str) -> Option<String> {
        let url = image_url(source)?;
        let Some(loaded) = self.loaded.as_ref() else {
            if self.urls.len() < MAX_REFERENCES && !self.urls.contains(&url) {
                self.urls.push(url);
            }
            return None;
        };
        if self.references >= MAX_REFERENCES {
            return None;
        }
        self.references += 1;
        let raster = loaded.get(&url)?;
        if self.bytes + raster.bytes > MAX_TOTAL_BYTES
            || self.pixels + raster.pixels > MAX_TOTAL_PIXELS
        {
            return None;
        }
        self.bytes += raster.bytes;
        self.pixels += raster.pixels;
        Some(raster.data.clone())
    }
}

struct Raster {
    data: String,
    bytes: usize,
    pixels: u64,
}

fn image_url(source: &str) -> Option<Url> {
    let mut url = Url::parse(&validated_url(source)?).ok()?;
    let domain = url.domain()?;
    if url.scheme() != "https"
        || url.port_or_known_default() != Some(443)
        || !domain.contains('.')
        || domain.ends_with('.')
        || domain == "home.arpa"
        || url.path().to_ascii_lowercase().ends_with(".svg")
        || url.path().to_ascii_lowercase().ends_with(".svgz")
        || [
            ".localhost",
            ".local",
            ".internal",
            ".home.arpa",
            ".onion",
            ".invalid",
            ".test",
            ".example",
        ]
        .iter()
        .any(|suffix| domain.ends_with(suffix))
    {
        return None;
    }
    // A fragment is not part of an HTTP request.
    url.set_fragment(None);
    Some(url)
}

// Conservative IPv4-only policy. Deny special-use blocks, including shared
// carrier space, benchmarking, documentation, multicast and reserved space.
fn public_ipv4(ip: Ipv4Addr) -> bool {
    let [a, b, c, _] = ip.octets();
    !matches!(
        (a, b, c),
        (0 | 10 | 127 | 224..=255, _, _)
            | (100, 64..=127, _)
            | (169, 254, _)
            | (172, 16..=31, _)
            | (192, 168, _)
            | (192, 0, 0 | 2)
            | (192, 88, 99)
            | (198, 18 | 19, _)
            | (198, 51, 100)
            | (203, 0, 113)
    )
}

fn checked_addresses(addresses: impl IntoIterator<Item = SocketAddr>) -> Option<Vec<SocketAddr>> {
    let mut safe = Vec::new();
    for address in addresses {
        if address.port() != 443 {
            return None;
        }
        match address.ip() {
            IpAddr::V4(ip) if public_ipv4(ip) => safe.push(address),
            IpAddr::V4(_) => return None,
            // Do not connect over IPv6 in this increment, including mapped IPv4.
            IpAddr::V6(_) => {}
        }
        if safe.len() > 32 {
            return None;
        }
    }
    (!safe.is_empty()).then_some(safe)
}

struct DnsGuard;
impl Drop for DnsGuard {
    fn drop(&mut self) {
        DNS_BUSY.store(false, Ordering::Release);
    }
}

fn resolve_public(domain: &str, deadline: Instant) -> Option<Vec<SocketAddr>> {
    // OS DNS may block indefinitely. Bound waiting and allow at most one
    // outstanding resolver worker, even after a timeout.
    let wait = deadline
        .checked_duration_since(Instant::now())?
        .min(Duration::from_secs(3));
    if DNS_BUSY.swap(true, Ordering::AcqRel) {
        return None;
    }
    let guard = DnsGuard;
    let (sender, receiver) = mpsc::sync_channel(1);
    let domain = format!("{domain}.");
    let _worker = std::thread::Builder::new()
        .spawn(move || {
            let _guard = guard;
            let result = (domain.as_str(), 443)
                .to_socket_addrs()
                .ok()
                .and_then(checked_addresses);
            let _ = sender.send(result);
        })
        .ok()?;
    receiver.recv_timeout(wait).ok().flatten()
}

fn raster_kind(value: &str) -> Option<&'static str> {
    match value
        .split(';')
        .next()?
        .trim()
        .to_ascii_lowercase()
        .as_str()
    {
        "image/png" => Some("image.png"),
        "image/jpeg" => Some("image.jpg"),
        "image/gif" => Some("image.gif"),
        "image/webp" => Some("image.webp"),
        _ => None,
    }
}

fn download(
    url: &Url,
    budget: usize,
    deadline: Instant,
    consumed: &mut usize,
) -> Option<(&'static str, Vec<u8>)> {
    let domain = url.domain()?;
    let addresses = resolve_public(domain, deadline)?;
    let timeout = deadline
        .checked_duration_since(Instant::now())?
        .min(REQUEST_TIMEOUT);
    // Pin the checked DNS result, keep the original HTTPS host for TLS/SNI,
    // and disable redirects/proxies so no unchecked destination is contacted.
    let client = Client::builder()
        .no_proxy()
        .redirect(redirect::Policy::none())
        .referer(false)
        .https_only(true)
        .http1_only()
        .no_gzip()
        .no_brotli()
        .no_deflate()
        .no_zstd()
        .resolve_to_addrs(domain, &addresses)
        .connect_timeout(timeout)
        .timeout(timeout)
        .build()
        .ok()?;
    let mut response = client
        .get(url.clone())
        .header(header::ACCEPT, "image/png,image/jpeg,image/gif,image/webp")
        .header(header::ACCEPT_ENCODING, "identity")
        .send()
        .ok()?;
    if response.status().as_u16() != 200
        || !addresses.contains(&response.remote_addr()?)
        || response
            .content_length()
            .is_some_and(|len| len > budget as u64)
    {
        return None;
    }
    if response
        .headers()
        .get_all(header::CONTENT_ENCODING)
        .iter()
        .count()
        > 1
        || response
            .headers()
            .get_all(header::CONTENT_TYPE)
            .iter()
            .count()
            != 1
    {
        return None;
    }
    if let Some(encoding) = response.headers().get(header::CONTENT_ENCODING)
        && !encoding.to_str().ok()?.eq_ignore_ascii_case("identity")
    {
        return None;
    }
    let kind = raster_kind(
        response
            .headers()
            .get(header::CONTENT_TYPE)?
            .to_str()
            .ok()?,
    )?;
    let mut bytes = Vec::new();
    let mut buffer = [0u8; 8192];
    loop {
        if Instant::now() >= deadline {
            return None;
        }
        let remaining = (budget + 1).saturating_sub(bytes.len()).min(buffer.len());
        if remaining == 0 {
            return None;
        }
        let count = response.read(&mut buffer[..remaining]).ok()?;
        if count == 0 {
            return Some((kind, bytes));
        }
        *consumed = (*consumed).saturating_add(count);
        bytes.extend_from_slice(&buffer[..count]);
        if bytes.len() > budget {
            return None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_non_https_and_unscoped_hosts() {
        for url in [
            "http://example.com/a.png",
            "https://localhost/a.png",
            "https://host.local/a.png",
            "https://home.arpa/a.png",
            "https://127.0.0.1/a.png",
            "https://2130706433/a.png",
            "https://[::1]/a.png",
            "https://user@host.com/a.png",
            "https://host.com:8443/a.png",
            "//host.com/a.png",
            "data:image/png;base64,x",
            "https://host.com/a.SVG",
        ] {
            assert!(image_url(url).is_none(), "accepted {url}");
        }
        assert!(image_url("https://example.com/a.png?q=1").is_some());
    }

    #[test]
    fn filters_special_addresses_and_mixed_dns_answers() {
        for ip in [
            "0.0.0.0",
            "10.0.0.1",
            "100.64.0.1",
            "127.0.0.1",
            "169.254.169.254",
            "172.16.0.1",
            "192.168.0.1",
            "192.0.0.1",
            "192.0.2.1",
            "192.88.99.1",
            "198.18.0.1",
            "198.51.100.1",
            "203.0.113.1",
            "224.0.0.1",
            "240.0.0.1",
        ] {
            assert!(!public_ipv4(ip.parse().unwrap()), "accepted {ip}");
        }
        let public: SocketAddr = "8.8.8.8:443".parse().unwrap();
        let private: SocketAddr = "10.0.0.1:443".parse().unwrap();
        assert_eq!(checked_addresses([public]), Some(vec![public]));
        assert!(checked_addresses([public, private]).is_none());
        assert!(checked_addresses(["8.8.8.8:80".parse().unwrap()]).is_none());
        assert!(checked_addresses(["[::ffff:127.0.0.1]:443".parse().unwrap()]).is_none());
    }

    #[test]
    fn discovery_deduplicates_and_is_inert() {
        let mut images = RemoteImages::default();
        for n in 0..16 {
            assert!(
                images
                    .resolve(&format!("https://example.com/{n}.png"))
                    .is_none()
            );
        }
        assert!(images.resolve("https://example.com/0.png#x").is_none());
        assert_eq!(images.urls.len(), MAX_REFERENCES);
        assert_eq!(images.domains(), vec!["example.com"]);
        assert!(images.loaded.is_none());
        assert_eq!(images.bytes, 0);
    }

    #[test]
    fn only_img_src_is_discovered_and_no_network_on_pathless_render() {
        let remote = Arc::new(Mutex::new(RemoteImages::default()));
        let input = r#"![Valid](https://example.com/a.png)

<img src="https://example.org/b.png" alt="HTML" srcset="https://ignored.com/c.png 2x">

[Link](https://link.com/)

<script><img src="https://script.com/a.png"></script>

<img src="http://insecure.com/a.png">"#;
        let (html, _) =
            crate::renderer::render_with_resources(input, None, Some(Arc::clone(&remote)));
        assert_eq!(
            remote.lock().unwrap().domains(),
            vec!["example.com", "example.org"]
        );
        assert!(!html.contains("src="));
        assert!(!crate::renderer::render(input).0.contains("<img"));
    }

    #[test]
    fn cached_raster_embedding_is_bounded_and_scoped() {
        let url = image_url("https://example.com/a.png").unwrap();
        let mut images = RemoteImages {
            loaded: Some(HashMap::from([(
                url,
                Raster {
                    data: "data:image/png;base64,AAAA".into(),
                    bytes: 2 * 1024 * 1024,
                    pixels: 10_000_000,
                },
            )])),
            ..RemoteImages::default()
        };
        assert!(images.resolve("https://elsewhere.com/a.png").is_none());
        assert!(images.resolve("https://example.com/a.png").is_some());
        assert!(images.resolve("https://example.com/a.png").is_none());
    }

    #[test]
    fn rejects_svg_and_unexpected_content_types() {
        assert_eq!(raster_kind("image/png; charset=binary"), Some("image.png"));
        for mime in ["image/svg+xml", "text/html", "application/octet-stream"] {
            assert!(raster_kind(mime).is_none());
        }
    }
}
