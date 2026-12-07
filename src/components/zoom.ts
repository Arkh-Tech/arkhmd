// Presentation only: finite CSS scales in the scriptless reader, no IPC or persistence.
const MIN = 80;
const MAX = 160;
const DEFAULT = 100;
const STEP = 10;
type Action = 'in' | 'out' | 'reset';

export function nextZoom(value: number, action: Action): number {
  if (action === 'reset') return DEFAULT;
  return Math.min(MAX, Math.max(MIN, value + (action === 'in' ? STEP : -STEP)));
}

export function createZoom(canChange: () => boolean, refresh: () => void, changed: () => void = () => {}) {
  const out = document.querySelector<HTMLButtonElement>('#zoom-out')!;
  const reset = document.querySelector<HTMLButtonElement>('#zoom-reset')!;
  const increase = document.querySelector<HTMLButtonElement>('#zoom-in')!;
  const label = document.querySelector<HTMLElement>('#zoom-value')!;
  let frame: HTMLIFrameElement | undefined;
  let reader: Document | undefined;
  let value = DEFAULT;

  function updateControls(): void {
    out.disabled = !reader || value === MIN;
    increase.disabled = !reader || value === MAX;
    reset.disabled = !reader;
    label.textContent = `${value}%`;
    reset.setAttribute('aria-label', `Tamanho do texto: ${value}%. Restaurar para 100%`);
  }
  function syncReader(): void {
    // A WebView may replace the inner Document while retaining the iframe.
    const current = frame?.contentDocument;
    const next = current?.getElementById('markdown-content') ? current : undefined;
    if (next === reader) return;
    reader = next;
    if (reader) {
      reader.documentElement.setAttribute('data-reader-zoom', String(value));
    }
    updateControls();
    refresh();
  }
  function setValue(next: number): boolean {
    if (!Number.isInteger(next) || next < MIN || next > MAX || (next - MIN) % STEP !== 0) return false;
    syncReader();
    if (next === value) return true;
    const scrolling = reader?.scrollingElement;
    const extent = scrolling ? scrolling.scrollHeight - scrolling.clientHeight : 0;
    const progress = scrolling && extent > 0 ? Math.min(1, Math.max(0, scrolling.scrollTop / extent)) : 0;
    value = next;
    reader?.documentElement.setAttribute('data-reader-zoom', String(value));
    // Preserve approximate vertical progress after text reflows, not a pixel offset.
    if (scrolling) scrolling.scrollTop = progress * Math.max(0, scrolling.scrollHeight - scrolling.clientHeight);
    updateControls();
    refresh();
    changed();
    return true;
  }
  function apply(action: Action): void {
    if (!canChange()) return;
    syncReader();
    if (!reader) return;
    setValue(nextZoom(value, action));
  }
  out.addEventListener('click', () => apply('out'));
  reset.addEventListener('click', () => apply('reset'));
  increase.addEventListener('click', () => apply('in'));
  // Native menu accelerators work at window level; do not also handle DOM
  // keydown, which may be swallowed by the reader or duplicate menu events.
  window.addEventListener('arkhmd-zoom-in', () => apply('in'));
  window.addEventListener('arkhmd-zoom-out', () => apply('out'));
  window.addEventListener('arkhmd-zoom-reset', () => apply('reset'));
  updateControls();
  return {
    getValue: () => value,
    setValue,
    attach(nextFrame: HTMLIFrameElement): void {
      frame?.removeEventListener('load', syncReader);
      frame = nextFrame;
      frame.addEventListener('load', syncReader);
      syncReader();
    },
  };
}
