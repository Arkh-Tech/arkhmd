import { applyTheme } from './components/themes.js';
import { openExternalLink, openNativeDialog, renderInitialDocument, showDocument, type RenderedDocument } from './components/document.js';
import { createDocumentsPanel, requestSession, type SessionSnapshot } from './components/documents.js';
import { watchExternalLinks } from './components/external-links.js';
import { createSearch } from './components/search.js';
import { createZoom } from './components/zoom.js';
import { installCodeCopy } from './components/code-copy.js';
import { createReadingViews, restoreDetails, restorePosition, type ReadingView } from './components/reading-state.js';

const root = document.documentElement;
const theme = document.querySelector<HTMLSelectElement>('#theme');
const toggle = document.querySelector<HTMLButtonElement>('#toggle-sidebar');
const sidebar = document.querySelector<HTMLElement>('#sidebar');
const close = document.querySelector<HTMLButtonElement>('#close-sidebar');
if (!theme || !toggle || !sidebar || !close) throw new Error('ArkhMD: interface incompleta');

let frame: HTMLIFrameElement | undefined;
let outline: ReturnType<typeof showDocument> | undefined;
theme.value = 'arkh-dark';
applyTheme(root, theme.value);
theme.addEventListener('change', () => {
  if (!applyTheme(root, theme.value)) theme.value = root.dataset.theme ?? 'arkh-dark';
  if (frame?.contentDocument) applyTheme(frame.contentDocument.documentElement, theme.value);
  outline?.refresh();
});

function setSidebarVisible(visible: boolean): void {
  if (!sidebar || !toggle) return;
  sidebar.hidden = !visible;
  toggle.setAttribute('aria-expanded', String(visible));
  outline?.refresh();
}
const narrow = window.matchMedia('(max-width: 740px)');
setSidebarVisible(!narrow.matches);
narrow.addEventListener('change', (event) => {
  if (event.matches) {
    if (sidebar.contains(document.activeElement)) toggle.focus();
    setSidebarVisible(false);
  }
});
toggle.addEventListener('click', () => setSidebarVisible(sidebar.hidden));
function closeSidebar(): void {
  setSidebarVisible(false);
  toggle?.focus();
}
close.addEventListener('click', closeSidebar);
sidebar.addEventListener('keydown', (event) => {
  if (event.key === 'Escape') {
    event.preventDefault();
    closeSidebar();
  }
});

const viewer = document.querySelector<HTMLElement>('#reading-surface')!;
const nav = document.querySelector<HTMLElement>('#toc')!;
const status = document.querySelector<HTMLElement>('#document-status')!;
const loading = document.querySelector<HTMLElement>('#loading')!;
const message = document.querySelector<HTMLElement>('#loading-message')!;
const count = document.querySelector<HTMLElement>('#toc-count')!;
const openButton = document.querySelector<HTMLButtonElement>('#open-document')!;
const nameLabel = document.querySelector<HTMLElement>('#document-name')!;
const metaLabel = document.querySelector<HTMLElement>('#document-meta')!;
const errorBox = document.querySelector<HTMLElement>('#document-error')!;
const aboutButton = document.querySelector<HTMLButtonElement>('#open-about')!;
const aboutModal = document.querySelector<HTMLElement>('#about-modal')!;
const aboutClose = document.querySelector<HTMLButtonElement>('#close-about')!;
const aboutCloseIcon = document.querySelector<HTMLButtonElement>('#close-about-icon')!;
const aboutSite = document.querySelector<HTMLButtonElement>('#about-site')!;
let busy = false;
let pendingNativeDocument = false;
let activeId: number | null = null;
let activeOutline: HTMLElement | undefined;
let pendingNativeError: string | undefined;
let openingLink = false;
let disposeLinks: (() => void) | undefined;
let disposeCodeCopy: (() => void) | undefined;
let previousFocus: HTMLElement | null = null;
const modalBackground = Array.from(document.querySelectorAll<HTMLElement>('.toolbar, .workspace, .statusbar'));
const modalControls = [aboutCloseIcon, aboutSite, aboutClose];
const search = createSearch(() => aboutModal.hidden && !busy, () => outline?.refresh());
const zoom = createZoom(() => aboutModal.hidden && !busy, () => outline?.refresh());
const readingViews = createReadingViews();
const documents = createDocumentsPanel(nav, count,
  (id, heading, expand) => void changeSession('select_document', id, heading, expand),
  id => void changeSession('close_document', id));

function openAboutModal(): void {
  if (!aboutModal.hidden) return;
  previousFocus = document.activeElement instanceof HTMLElement ? document.activeElement : null;
  aboutModal.hidden = false;
  for (const element of modalBackground) element.inert = true;
  aboutCloseIcon.focus({ preventScroll: true });
}

function closeAboutModal(): void {
  aboutModal.hidden = true;
  for (const element of modalBackground) element.inert = false;
  previousFocus?.focus({ preventScroll: true });
  previousFocus = null;
}

aboutButton.addEventListener('click', openAboutModal);
aboutClose.addEventListener('click', closeAboutModal);
aboutCloseIcon.addEventListener('click', closeAboutModal);
aboutModal.addEventListener('click', (event) => {
  if (event.target === aboutModal) closeAboutModal();
});
aboutModal.addEventListener('keydown', (event) => {
  if (event.key === 'Escape') {
    event.preventDefault();
    closeAboutModal();
  } else if (event.key === 'Tab') {
    const index = modalControls.indexOf(document.activeElement as HTMLButtonElement);
    const next = (index + (event.shiftKey ? -1 : 1) + modalControls.length) % modalControls.length;
    event.preventDefault();
    modalControls[next].focus();
  }
});
aboutSite.addEventListener('click', () => {
  if (openingLink) return;
  openingLink = true;
  void openExternalLink('https://arkhtech.com.br').catch((error: unknown) => {
    closeAboutModal();
    status.textContent = String(error).slice(0, 300);
  }).finally(() => { openingLink = false; });
});


async function requestExternalLink(url: string, source: HTMLIFrameElement): Promise<void> {
  if (busy || openingLink || frame !== source) return;
  openingLink = true;
  try {
    const opened = await openExternalLink(url);
    if (frame === source) status.textContent = opened ? 'Abertura solicitada ao navegador.' : 'Abertura cancelada.';
  } catch (error) {
    if (frame === source) status.textContent = String(error).slice(0, 300);
  } finally {
    openingLink = false;
  }
}

function setBusy(value: boolean): void {
  busy = value;
  openButton.disabled = value;
  nav.inert = value;
  viewer.setAttribute('aria-busy', String(value));
  if (!value) drainNativeEvents();
}

function showError(error: unknown): void {
  const detail = error instanceof Error ? error.message : String(error);
  errorBox.textContent = detail.slice(0, 500);
  errorBox.hidden = false;
  document.body.dataset.loadState = 'error';
  status.textContent = frame ? 'Falha na abertura · documento anterior preservado' : 'Falha no carregamento';
  if (!frame) {
    message.textContent = 'Não foi possível carregar o documento. Use Abrir para tentar outro arquivo.';
    count.textContent = 'Documentos indisponíveis';
  }
}

function clearError(): void {
  errorBox.hidden = true;
  errorBox.textContent = '';
}

function bindReaderEvents(doc: Document): void {
  const target = doc.defaultView ?? doc;
  // Native Tauri events deliver files. Never let DOM drops navigate the WebView.
  for (const type of ['dragenter', 'dragover', 'drop']) {
    target.addEventListener(type, (event) => event.preventDefault(), true);
  }
}

async function displayDocument([html, urls]: RenderedDocument, name: string, embedded: boolean, saved: ReadingView | undefined): Promise<void> {
  const child = document.createElement('iframe');
  child.title = embedded ? 'Documento Markdown de exemplo' : 'Documento Markdown';
  child.className = 'document-frame';
  child.setAttribute('sandbox', 'allow-same-origin');
  child.setAttribute('referrerpolicy', 'no-referrer');
  child.hidden = true;
  child.src = 'viewer.html';
  const nextNav = document.createElement('div');
  let nextOutline: ReturnType<typeof showDocument> | undefined;
  try {
    await new Promise<void>((resolve, reject) => {
      const timeout = window.setTimeout(() => reject(new Error('Tempo limite da área de leitura')), 10000);
      child.addEventListener('load', () => {
        window.clearTimeout(timeout);
        resolve();
      }, { once: true });
      viewer.append(child);
    });
    nextOutline = showDocument(child, html, nextNav, root.dataset.theme ?? 'arkh-dark');
    if (!child.contentDocument) throw new Error('Área de leitura indisponível');
    bindReaderEvents(child.contentDocument);
    if (saved) restoreDetails(child.contentDocument, saved);
  } catch (error) {
    nextOutline?.dispose();
    child.remove();
    throw error;
  }
  // Commit only after the new document and outline are ready.
  readingViews.remember(activeId, frame?.contentDocument, search.snapshot());
  outline?.dispose();
  disposeCodeCopy?.();
  disposeLinks?.();
  frame?.remove();
  frame = child;
  outline = nextOutline;
  activeOutline = nextNav;
  nameLabel.textContent = embedded ? 'Boas-vindas' : name;
  nameLabel.title = name;
  metaLabel.textContent = embedded ? 'welcome.md · documento incorporado' : 'Arquivo local · UTF-8';
  loading.hidden = true;
  child.hidden = false;
  viewer.classList.add('has-document');
  outline.refresh();
  clearError();
  document.body.dataset.loadState = 'ready';
  disposeLinks = watchExternalLinks(child, urls,
    (url) => void requestExternalLink(url, child),
    () => { status.textContent = 'Navegação de links limitada · endereços disponíveis no documento'; },
  );
  disposeCodeCopy = installCodeCopy(child, document,
    () => frame === child && !busy && aboutModal.hidden);
  zoom.attach(child);
  search.attach(child.contentDocument!, saved?.search);
  status.textContent = 'Documento renderizado · UTF-8';
}

async function applySession(snapshot: SessionSnapshot, expand?: boolean): Promise<void> {
  const switched = !frame || activeId !== snapshot.active;
  const saved = switched ? readingViews.get(snapshot.active) : undefined;
  if (switched) {
    await displayDocument(snapshot.rendered, snapshot.name, snapshot.active === null, saved);
    activeId = snapshot.active;
  }
  documents.update(snapshot, activeOutline, expand);
  readingViews.retain(snapshot.entries.map(([id]) => id));
  if (saved && frame?.contentDocument) restorePosition(frame.contentDocument, saved);
  clearError();
  document.body.dataset.loadState = 'ready';
  outline?.refresh();
}

async function syncNativeDocuments(): Promise<void> {
  if (busy) return;
  setBusy(true);
  try {
    await applySession(await requestSession('list_documents'));
  } catch (error) {
    showError(error);
  } finally {
    setBusy(false);
  }
}

async function changeSession(command: 'select_document' | 'close_document', id: number,
  heading?: number, expand?: boolean): Promise<void> {
  if (busy || openingLink || !aboutModal.hidden) return;
  setBusy(true);
  let focusId: number | null = activeId;
  let focusHeading: number | undefined;
  try {
    const snapshot = await requestSession(command, id);
    await applySession(snapshot, expand);
    focusId = command === 'close_document' ? snapshot.active : id;
    if (heading !== undefined && snapshot.active === id) {
      documents.jump(heading);
      focusHeading = heading;
    }
  } catch (error) {
    showError(error);
  } finally {
    setBusy(false);
    if (!busy) {
      if (focusId === null) openButton.focus({ preventScroll: true });
      else if (focusHeading === undefined || !documents.focusHeading(focusHeading)) documents.focusHeader(focusId);
    }
  }
}

openButton.addEventListener('click', () => {
  if (!busy) void openNativeDialog().catch(showError);
});
bindReaderEvents(document);

function drainNativeEvents(): void {
  if (busy) return;
  if (pendingNativeDocument) {
    pendingNativeDocument = false;
    void syncNativeDocuments();
    return;
  }
  if (pendingNativeError !== undefined) {
    const error = pendingNativeError;
    pendingNativeError = undefined;
    showError(error);
  }
}

window.addEventListener('arkhmd-native-drop', (event) => {
  const detail: unknown = (event as CustomEvent<unknown>).detail;
  if (!detail || typeof detail !== 'object') return;
  if ('error' in detail && typeof detail.error === 'string') {
    pendingNativeError = detail.error;
    drainNativeEvents();
    return;
  }
  if ('changed' in detail && detail.changed === true) {
    pendingNativeDocument = true;
    drainNativeEvents();
  }
});

async function loadInitialDocument(): Promise<void> {
  setBusy(true);
  let phase = 'Comunicação com o motor Markdown';
  try {
    const [, , startupError] = await renderInitialDocument();
    phase = 'Área de leitura';
    await applySession(await requestSession('list_documents'));
    if (startupError) {
      showError(startupError);
      status.textContent = 'Falha na abertura inicial · boas-vindas';
    }
  } catch (error) {
    const detail = error instanceof Error ? error.message : String(error);
    showError(`${phase}: ${detail}`);
    console.error(`ArkhMD: ${phase}`, error);
  } finally {
    setBusy(false);
    if (document.activeElement === document.body) openButton.focus({ preventScroll: true });
  }
}

void loadInitialDocument();
