// Clipboard presentation belongs to the trusted parent, not to document scripts.
const MAX_CONTROLS = 1000;
const MAX_COPY_LENGTH = 4 * 1024 * 1024;

export async function copyPlainText(host: Document, text: string, returnFocus: () => void): Promise<boolean> {
  if (!text || text.length > MAX_COPY_LENGTH) return false;
  // Run the compatibility path synchronously during the original user gesture.
  // A sandboxed iframe/custom protocol may not expose the modern Clipboard API.
  const field = host.createElement('textarea');
  field.className = 'clipboard-buffer';
  field.readOnly = true;
  field.tabIndex = -1;
  field.value = text;
  let copied = false;
  try {
    host.body.append(field);
    field.focus({ preventScroll: true });
    field.select();
    copied = host.execCommand('copy');
  } catch {
    // Some WebViews disable the legacy command.
  } finally {
    field.remove();
    returnFocus();
  }
  if (copied) return true;
  try {
    const clipboard = host.defaultView?.navigator.clipboard;
    if (!clipboard) return false;
    await clipboard.writeText(text);
    return true;
  } catch {
    return false;
  }
}

// The Rust sanitizer emits only canonical language classes. No detection in JS.
export function codeLanguageLabel(value: string | null): string {
  if (value === 'language-PlainText') return 'Texto simples';
  const label = /^language-([A-Za-z0-9+#-]{1,32})$/.exec(value ?? '')?.[1];
  return label ?? 'Código';
}

// Parent-owned controls cover the matching inert slots in the scriptless reader.
// WebKit can suppress even parent-registered event handlers inside that frame.
export function installCodeCopy(frame: HTMLIFrameElement, host: Document, isActive: () => boolean): () => void {
  const reader = frame.contentDocument;
  const article = reader?.getElementById('markdown-content');
  const surface = frame.parentElement;
  const view = host.defaultView;
  if (!reader || !article || !surface || !view) return () => {};
  const layer = host.createElement('div');
  layer.className = 'code-copy-layer';
  const live = host.createElement('span');
  live.className = 'code-copy-live';
  live.setAttribute('role', 'status');
  layer.append(live);
  const controls: { slot: HTMLElement; button: HTMLButtonElement; dispose: () => void }[] = [];
  let disposed = false;
  let animation: number | undefined;
  let fallback: number | undefined;
  let lastGeometry = '';
  let movingUntil = 0;
  let dirty = true;

  function current(): boolean {
    return !disposed && !host.hidden && isActive() && frame.isConnected && frame.contentDocument === reader;
  }

  // Only show controls fully inside the reader and not clipped by a nested
  // scrollport or collapsed details. Never cover an unrelated part of the text.
  function visibleSlot(slot: HTMLElement): DOMRect | undefined {
    if (!reader || !slot.isConnected) return;
    const rect = slot.getBoundingClientRect();
    if (rect.width < 1 || rect.height < 1 || rect.left < 0 || rect.top < 0 ||
        rect.right > reader.documentElement.clientWidth || rect.bottom > reader.documentElement.clientHeight) return;
    for (const x of [rect.left + .5, rect.right - .5]) {
      for (const y of [rect.top + .5, rect.bottom - .5]) {
        if (reader.elementFromPoint(x, y) !== slot) return;
      }
    }
    return rect;
  }

  for (const code of Array.from(article.querySelectorAll('pre > code'))) {
    if (controls.length >= MAX_CONTROLS) break;
    const pre = code.parentElement!;
    if (pre.parentElement?.classList.contains('arkhmd-code-block')) continue;
    const wrapper = reader.createElement('div');
    wrapper.className = 'arkhmd-code-block';
    const actions = reader.createElement('div');
    actions.className = 'arkhmd-code-actions';
    const language = reader.createElement('span');
    language.className = 'arkhmd-code-language';
    language.textContent = codeLanguageLabel(code.getAttribute('class'));
    const slot = reader.createElement('span');
    slot.className = 'arkhmd-code-copy-slot';
    slot.setAttribute('aria-hidden', 'true');
    actions.append(language, slot);
    pre.before(wrapper);
    wrapper.append(actions, pre);

    const button = host.createElement('button');
    button.type = 'button';
    button.className = 'arkhmd-code-copy';
    button.textContent = 'Copiar';
    button.title = 'Copiar bloco de código';
    button.setAttribute('aria-label', 'Copiar bloco de código');
    button.hidden = true;
    layer.append(button);
    let pending = false;
    let timer: number | undefined;
    function feedback(ok: boolean): void {
      if (!current() || !button.isConnected) return;
      button.textContent = ok ? 'Copiado' : 'Falhou';
      live.textContent = ok ? 'Código copiado.' : 'Não foi possível copiar. Selecione o código e use Ctrl+C / Cmd+C.';
      button.title = live.textContent;
      timer = view!.setTimeout(() => {
        button.textContent = 'Copiar';
        button.title = 'Copiar bloco de código';
        timer = undefined;
      }, 2200);
    }
    function click(event: MouseEvent): void {
      if (!event.isTrusted || !current() || pending || button.hidden) return;
      const rect = visibleSlot(slot);
      if (!rect) return;
      // A scroll between painting and the click must not copy a different block.
      const origin = frame.getBoundingClientRect();
      if (event.detail !== 0 && (event.clientX < origin.left + frame.clientLeft + rect.left ||
          event.clientX > origin.left + frame.clientLeft + rect.right ||
          event.clientY < origin.top + frame.clientTop + rect.top ||
          event.clientY > origin.top + frame.clientTop + rect.bottom)) return;
      const text = code.textContent ?? '';
      pending = true;
      if (timer !== undefined) view!.clearTimeout(timer);
      button.textContent = 'Copiando';
      live.textContent = '';
      void copyPlainText(host, text, () => {
        if (current() && button.isConnected && !button.hidden) button.focus({ preventScroll: true });
      }).then(feedback, () => feedback(false)).finally(() => { pending = false; });
    }
    function wheel(event: WheelEvent): void {
      if (!current() || event.ctrlKey || event.metaKey) return;
      const scrolling = reader?.scrollingElement;
      if (!scrolling) return;
      const unit = event.deltaMode === 1 ? 16 : event.deltaMode === 2 ? scrolling.clientHeight : 1;
      event.preventDefault();
      scrolling.scrollBy(event.deltaX * unit, event.deltaY * unit);
      schedule();
    }
    button.addEventListener('click', click);
    button.addEventListener('wheel', wheel, { passive: false });
    controls.push({ slot, button, dispose: () => {
      button.removeEventListener('click', click);
      button.removeEventListener('wheel', wheel);
      if (timer !== undefined) view!.clearTimeout(timer);
    } });
  }
  if (!controls.length) return () => {};
  surface.append(layer);

  // Coalesce delivered events, and keep a bounded fallback for scriptless
  // WebKit frames that do not reliably deliver scroll/toggle/load callbacks.
  // Only follow changing geometry at frame rate; a static reader sleeps.
  function requestFrame(): void {
    if (!disposed && !host.hidden && animation === undefined) {
      animation = view!.requestAnimationFrame(sync);
    }
  }
  function schedule(): void {
    dirty = true;
    requestFrame();
  }
  function sync(now: number): void {
    animation = undefined;
    if (!current()) {
      layer.hidden = true;
      lastGeometry = '';
      movingUntil = 0;
      return;
    }
    if (layer.hidden) layer.hidden = false;
    const origin = frame.getBoundingClientRect();
    const bounds = layer.getBoundingClientRect();
    const scrolling = reader!.scrollingElement;
    const geometry = [origin.left, origin.top, origin.width, origin.height, bounds.left, bounds.top,
      scrolling?.scrollTop, scrolling?.scrollLeft, scrolling?.scrollHeight, scrolling?.scrollWidth,
      reader!.documentElement.clientWidth, reader!.documentElement.clientHeight].join(':');
    const changed = geometry !== lastGeometry;
    if (changed && lastGeometry) movingUntil = now + 180;
    lastGeometry = geometry;
    if (dirty || changed) {
      dirty = false;
      // Read every slot before updating any of the parent controls.
      const positions = controls.map(({ slot }) => visibleSlot(slot));
      controls.forEach(({ button }, index) => {
        const rect = positions[index];
        if (button.hidden !== !rect) button.hidden = !rect;
        if (!rect) return;
        // CSSOM uses only measured numeric geometry in the trusted parent.
        const left = `${origin.left + frame.clientLeft + rect.left - bounds.left}px`;
        const top = `${origin.top + frame.clientTop + rect.top - bounds.top}px`;
        const width = `${rect.width}px`;
        const height = `${rect.height}px`;
        if (button.style.left !== left) button.style.left = left;
        if (button.style.top !== top) button.style.top = top;
        if (button.style.width !== width) button.style.width = width;
        if (button.style.height !== height) button.style.height = height;
      });
    }
    if (now < movingUntil) requestFrame();
  }
  function stopScheduling(): void {
    if (animation !== undefined) view!.cancelAnimationFrame(animation);
    if (fallback !== undefined) view!.clearInterval(fallback);
    animation = fallback = undefined;
    movingUntil = 0;
    lastGeometry = '';
  }
  function visibilityChanged(): void {
    if (disposed) return;
    if (host.hidden) {
      stopScheduling();
      layer.hidden = true;
    } else {
      if (fallback === undefined) fallback = view!.setInterval(schedule, 150);
      schedule();
    }
  }
  // These events are optimizations, not a prerequisite for correctness.
  reader.addEventListener('scroll', schedule, true);
  reader.addEventListener('toggle', schedule, true);
  reader.addEventListener('load', schedule, true);
  view.addEventListener('resize', schedule);
  host.addEventListener('visibilitychange', visibilityChanged);
  visibilityChanged();
  return () => {
    disposed = true;
    stopScheduling();
    reader.removeEventListener('scroll', schedule, true);
    reader.removeEventListener('toggle', schedule, true);
    reader.removeEventListener('load', schedule, true);
    view.removeEventListener('resize', schedule);
    host.removeEventListener('visibilitychange', visibilityChanged);
    for (const control of controls) control.dispose();
    layer.remove();
  };
}
