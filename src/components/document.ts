import { applyTheme } from './themes.js';
import { activeHeading } from './outline.js';

const allowedStyles: Readonly<Record<string, readonly string[]>> = {
  'color': ['green', 'red', 'blue', 'gray', 'grey'],
  'text-align': ['left', 'center', 'right', 'justify'],
  'font-weight': ['normal', 'bold', '400', '700'],
  'font-style': ['normal', 'italic'],
  'text-decoration': ['underline', 'line-through', 'none'],
};

export function presentationClasses(style: string): string[] {
  const selected = new Map<string, string>();
  for (const part of style.split(';')) {
    const [property, value, ...extra] = part.split(':');
    if (!property || !value || extra.length) continue;
    if (Object.hasOwn(allowedStyles, property) && allowedStyles[property].includes(value)) {
      selected.set(property, value);
    }
  }
  return [...selected].map(([property, value]) => `md-${property}-${value}`);
}

export function headingLabel(text: string): string {
  return text.replace(/\s+/gu, ' ').trim();
}

export function showDocument(frame: HTMLIFrameElement, sanitizedHtml: string, nav: HTMLElement, theme: string): { count: number; refresh: () => void; dispose: () => void } {
  const doc = frame.contentDocument;
  const content = doc?.getElementById('markdown-content');
  if (!doc || !content) throw new Error('Área de leitura indisponível');
  applyTheme(doc.documentElement, theme);
  // Only Rust-sanitized HTML enters this inert template in the scriptless frame.
  const template = doc.createElement('template');
  template.innerHTML = sanitizedHtml;
  for (const element of Array.from(template.content.querySelectorAll('[style]'))) {
    const classes = presentationClasses(element.getAttribute('style') ?? '');
    element.removeAttribute('style');
    element.classList.add(...classes);
  }
  content.replaceChildren(template.content);
  for (const table of Array.from(content.querySelectorAll('table'))) {
    const wrapper = doc.createElement('div');
    wrapper.className = 'table-scroll';
    wrapper.tabIndex = 0;
    wrapper.setAttribute('role', 'region');
    wrapper.setAttribute('aria-label', 'Tabela do documento');
    table.before(wrapper);
    wrapper.append(table);
  }
  for (const block of Array.from(content.querySelectorAll('pre'))) {
    block.tabIndex = 0;
    block.setAttribute('aria-label', 'Bloco de código');
  }
  nav.replaceChildren();
  const entries: { heading: HTMLElement; button: HTMLButtonElement }[] = [];
  for (const heading of Array.from(content.querySelectorAll<HTMLElement>('h1,h2,h3,h4,h5,h6'))) {
    const label = headingLabel(heading.textContent ?? '');
    if (!label) continue;
    const button = document.createElement('button');
    button.type = 'button';
    button.className = `toc-entry toc-level-${heading.tagName.slice(1)}`;
    button.textContent = label;
    button.addEventListener('click', () => {
      for (let parent = heading.parentElement; parent; parent = parent.parentElement) {
        if (parent.tagName === 'DETAILS') parent.setAttribute('open', '');
      }
      heading.scrollIntoView({ block: 'start' });
      refresh();
    });
    nav.append(button);
    entries.push({ heading, button });
  }
  let current = -1;
  let pending: number | undefined;
  function update(): void {
    pending = undefined;
    const scrolling = doc?.scrollingElement;
    if (!scrolling || !frame.clientHeight) return;
    const atEnd = scrolling.scrollHeight > scrolling.clientHeight + 2 &&
      scrolling.scrollTop + scrolling.clientHeight >= scrolling.scrollHeight - 2;
    const next = activeHeading(entries.map(({ heading }) => ({
      top: heading.getBoundingClientRect().top,
      visible: heading.getClientRects().length > 0,
    })), atEnd);
    if (current === next) return;
    entries[current]?.button.removeAttribute('aria-current');
    entries[next]?.button.setAttribute('aria-current', 'location');
    current = next;
  }
  function refresh(): void {
    if (pending === undefined) pending = window.requestAnimationFrame(update);
  }
  doc.addEventListener('scroll', refresh, { passive: true });
  doc.addEventListener('toggle', refresh, true);
  const observer = new ResizeObserver(refresh);
  observer.observe(frame);
  observer.observe(content);
  refresh();
  return {
    count: entries.length,
    refresh,
    dispose: () => {
      observer.disconnect();
      doc.removeEventListener('scroll', refresh);
      doc.removeEventListener('toggle', refresh, true);
      if (pending !== undefined) window.cancelAnimationFrame(pending);
    },
  };
}

export type RenderedDocument = [html: string, urls: string[]];

export function readRenderedDocument(result: unknown): RenderedDocument {
  if (!Array.isArray(result) || result.length !== 2 || typeof result[0] !== 'string' ||
      !Array.isArray(result[1]) || !result[1].every((url: unknown) => typeof url === 'string')) {
    throw new Error('Resposta inválida do motor Markdown');
  }
  return [result[0], result[1]];
}

export type InitialDocument = [name: string | null, rendered: RenderedDocument, error: string | null];

export function readInitialDocument(result: unknown): InitialDocument {
  if (!Array.isArray(result) || result.length !== 3 ||
      (result[0] !== null && typeof result[0] !== 'string') ||
      (result[2] !== null && typeof result[2] !== 'string')) {
    throw new Error('Resposta inválida do documento inicial');
  }
  return [result[0], readRenderedDocument(result[1]), result[2]];
}

export async function renderInitialDocument(): Promise<InitialDocument> {
  // Local build copies the official pinned ES module; no global Tauri API.
  const apiPath = '../vendor/tauri/core.js';
  const { invoke } = await import(apiPath) as { invoke: (command: string) => Promise<unknown> };
  const result = await invoke('render_example');
  return readInitialDocument(result);
}

export async function renderDocument(name: string, markdown: string): Promise<RenderedDocument> {
  const apiPath = '../vendor/tauri/core.js';
  const { invoke } = await import(apiPath) as { invoke: (command: string, args: { name: string; markdown: string }) => Promise<unknown> };
  const result = await invoke('render_document', { name, markdown });
  return readRenderedDocument(result);
}

export async function openNativeDialog(): Promise<void> {
  const apiPath = '../vendor/tauri/core.js';
  const { invoke } = await import(apiPath) as { invoke: (command: string) => Promise<unknown> };
  await invoke('open_document_dialog');
}

export async function openExternalLink(url: string): Promise<boolean> {
  const apiPath = '../vendor/tauri/core.js';
  const { invoke } = await import(apiPath) as { invoke: (command: string, args: { url: string }) => Promise<unknown> };
  const result = await invoke('open_external_link', { url });
  if (typeof result !== 'boolean') throw new Error('Resposta inválida da abertura de link');
  return result;
}
