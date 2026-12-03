// Only presentation/DOM routing: Rust supplies and revalidates every destination.
export function externalDestination(hash: string, urls: readonly string[]): string | undefined {
  const match = /^#arkhmd-external-([1-9][0-9]{0,2})$/u.exec(hash);
  if (!match) return undefined;
  const index = Number(match[1]) - 1;
  return index < 128 ? urls[index] : undefined;
}

export function watchExternalLinks(
  frame: HTMLIFrameElement, urls: readonly string[],
  request: (url: string) => void, unavailable: () => void,
): () => void {
  const doc = frame.contentDocument;
  const reader = frame.contentWindow;
  if (!urls.length || !doc || !reader) return () => {};
  const catalog = doc.querySelector<HTMLElement>('section.external-links');
  if (catalog) {
    catalog.hidden = true;
    const hint = catalog.querySelectorAll('p')[1];
    if (hint) hint.textContent = 'Endereços externos copiáveis. O ArkhMD não acessa esses endereços automaticamente.';
  }
  let previous = '';
  let observed = '';
  // The trusted parent observes native fragment navigation, rather than relying
  // on click/hashchange callbacks in a scriptless WebKit frame.
  const timer = window.setInterval(() => {
    if (frame.contentDocument !== doc || !frame.isConnected) return;
    const hash = reader.location.hash;
    if (hash === observed) return;
    observed = hash;
    const url = externalDestination(hash, urls);
    if (!url) {
      if (!hash.startsWith('#arkhmd-external-')) previous = hash;
      return;
    }
    try {
      // Replace only the fragment; no reload, scroll or external navigation.
      reader.history.replaceState(null, '', reader.location.href.split('#')[0] + previous);
      observed = reader.location.hash;
    } catch {
      // Keep the copyable catalog available if this WebView cannot rearm.
      if (catalog) catalog.hidden = false;
      unavailable();
    }
    request(url);
  }, 120);
  return () => window.clearInterval(timer);
}
