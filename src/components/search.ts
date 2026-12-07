// Search decisions are in Rust; the trusted parent maps returned UTF-16 ranges
// onto text nodes in the existing scriptless reader. Never insert query HTML.
export type Hit = [block: number, start: number, end: number];
type TextPart = { node: Text; start: number; end: number };
type Block = { text: string; parts: TextPart[] };
const blockTags = 'article,aside,blockquote,caption,dd,details,div,dl,dt,figcaption,figure,h1,h2,h3,h4,h5,h6,li,ol,p,pre,section,summary,table,tbody,td,th,thead,tfoot,tr,ul';
const MAX_TEXT = 4 * 1024 * 1024;
const MAX_BLOCKS = 100_000;
const MAX_PARTS = 100_000;
const MAX_MARKS = 12_000;

export function collectBlocks(doc: Document): Block[] {
  const content = doc.getElementById('markdown-content');
  if (!content) return [];
  const walker = doc.createTreeWalker(content, NodeFilter.SHOW_ELEMENT | NodeFilter.SHOW_TEXT, {
    acceptNode(node) {
      return node.nodeType === Node.ELEMENT_NODE && (node as Element).matches('[hidden], section.external-links, .arkhmd-code-actions')
        ? NodeFilter.FILTER_REJECT : NodeFilter.FILTER_ACCEPT;
    },
  });
  const blocks: Block[] = [];
  let current: Block | undefined;
  let parent: Element | null = null;
  let total = 0;
  let parts = 0;
  for (let node = walker.nextNode(); node; node = walker.nextNode()) {
    if (node.nodeType === Node.ELEMENT_NODE) {
      if ((node as Element).matches(`${blockTags},br,hr,img`)) current = undefined;
      continue;
    }
    const text = node as Text;
    if (!text.length) continue;
    const owner = text.parentElement?.closest(blockTags) ?? content;
    if (!current || parent !== owner) {
      current = { text: '', parts: [] };
      blocks.push(current);
      parent = owner;
    }
    total += text.length;
    parts += 1;
    if (total > MAX_TEXT || blocks.length > MAX_BLOCKS || parts > MAX_PARTS) {
      throw new Error('Documento excede o limite da pesquisa.');
    }
    const start = current.text.length;
    current.text += text.data;
    current.parts.push({ node: text, start, end: current.text.length });
  }
  return blocks;
}

export function readHits(result: unknown, blocks: readonly string[]): [Hit[], boolean] {
  if (!Array.isArray(result) || result.length !== 2 || !Array.isArray(result[0]) ||
      result[0].length > 1000 || typeof result[1] !== 'boolean') throw new Error('Resposta inválida da pesquisa');
  const hits: Hit[] = [];
  for (const hit of result[0]) {
    if (!Array.isArray(hit) || hit.length !== 3 || !hit.every(Number.isSafeInteger)) throw new Error('Intervalo inválido');
    const [block, start, end] = hit as Hit;
    const previous = hits.at(-1);
    if (block < 0 || block >= blocks.length || start < 0 || end <= start || end > blocks[block].length ||
        (previous && (block < previous[0] || (block === previous[0] && start < previous[2])))) {
      throw new Error('Intervalo inválido');
    }
    hits.push([block, start, end]);
  }
  return [hits, result[1]];
}

async function find(blocks: string[], query: string): Promise<[Hit[], boolean]> {
  const apiPath = '../vendor/tauri/core.js';
  const { invoke } = await import(apiPath) as { invoke: (command: string, args: { blocks: string[]; query: string }) => Promise<unknown> };
  return readHits(await invoke('search_document', { blocks, query }), blocks);
}

// Plan all pieces before touching the DOM. A match can span inline formatting.
export function highlight(doc: Document, blocks: Block[], hits: Hit[]): HTMLElement[][] {
  const groups: HTMLElement[][] = hits.map(() => []);
  const pieces: { node: Text; start: number; end: number; hit: number }[] = [];
  let blockIndex = -1;
  let partIndex = 0;
  for (const [i, [block, start, end]] of hits.entries()) {
    if (blockIndex !== block) { blockIndex = block; partIndex = 0; }
    const parts = blocks[block].parts;
    while (partIndex < parts.length && parts[partIndex].end <= start) partIndex++;
    for (let j = partIndex; j < parts.length && parts[j].start < end; j++) {
      const part = parts[j];
      pieces.push({ node: part.node, start: Math.max(start, part.start) - part.start,
        end: Math.min(end, part.end) - part.start, hit: i });
      if (pieces.length > MAX_MARKS) throw new Error('Muitos trechos formatados para destacar.');
    }
  }
  for (const piece of pieces.reverse()) {
    piece.node.splitText(piece.end);
    const selected = piece.node.splitText(piece.start);
    const mark = doc.createElement('mark');
    mark.className = 'arkhmd-search-hit';
    selected.replaceWith(mark);
    mark.append(selected);
    groups[piece.hit].push(mark);
  }
  for (const group of groups) group.reverse();
  return groups;
}

export function clearHighlights(groups: HTMLElement[][]): void {
  const parents = new Set<Node>();
  for (const group of groups) for (const mark of group) {
    if (!mark.parentNode) continue;
    parents.add(mark.parentNode);
    mark.replaceWith(...Array.from(mark.childNodes));
  }
  for (const parent of parents) parent.normalize();
}

export type SearchView = { query: string; open: boolean; current: number };

export function createSearch(canOpen: () => boolean, refresh: () => void) {
  const panel = document.querySelector<HTMLElement>('#search-panel')!;
  const button = document.querySelector<HTMLButtonElement>('#open-search')!;
  const input = document.querySelector<HTMLInputElement>('#search-query')!;
  const result = document.querySelector<HTMLElement>('#search-count')!;
  const prev = document.querySelector<HTMLButtonElement>('#search-prev')!;
  const next = document.querySelector<HTMLButtonElement>('#search-next')!;
  const close = document.querySelector<HTMLButtonElement>('#close-search')!;
  let reader: Document | undefined;
  let marks: HTMLElement[][] = [];
  let current = -1;
  let truncated = false;
  let revision = 0;
  let timer: number | undefined;
  let running = false;
  let queued = false;
  let composing = false;
  let resumeIndex: number | undefined;

  function reset(): void {
    clearHighlights(marks);
    marks = [];
    current = -1;
    truncated = false;
    prev.disabled = next.disabled = true;
    refresh();
  }
  function select(index: number, navigate = true): void {
    if (!marks.length) return;
    for (const mark of marks[current] ?? []) mark.classList.remove('arkhmd-search-current');
    current = (index + marks.length) % marks.length;
    const group = marks[current];
    for (const mark of group) {
      mark.classList.add('arkhmd-search-current');
      if (navigate) for (let parent = mark.parentElement; parent; parent = parent.parentElement) {
        if (parent.tagName === 'DETAILS') parent.setAttribute('open', '');
      }
    }
    if (navigate) group[0]?.scrollIntoView({ block: 'center', inline: 'nearest' });
    result.textContent = `${current + 1} de ${marks.length}${truncated ? '+' : ''}`;
    refresh();
  }
  async function run(): Promise<void> {
    if (running || !queued || panel.hidden || !reader || composing) return;
    queued = false;
    running = true;
    const token = revision;
    const doc = reader;
    try {
      const blocks = collectBlocks(doc);
      const [hits, limited] = await find(blocks.map(block => block.text), input.value);
      if (token !== revision || reader !== doc || panel.hidden) return;
      marks = highlight(doc, blocks, hits);
      truncated = limited;
      prev.disabled = next.disabled = !marks.length;
      if (marks.length) {
        const index = resumeIndex;
        select(index === undefined ? 0 : Math.min(marks.length - 1, Math.max(0, index)), index === undefined);
      } else result.textContent = 'Nenhum resultado';
      resumeIndex = undefined;
    } catch (error) {
      if (token === revision) {
        resumeIndex = undefined;
        reset();
        result.textContent = String(error).slice(0, 180);
      }
    } finally {
      running = false;
      if (queued && timer === undefined) void run();
    }
  }
  function invalidate(): void {
    revision++;
    resumeIndex = undefined;
    if (timer !== undefined) window.clearTimeout(timer);
    timer = undefined;
    queued = false;
    reset();
  }
  function schedule(restoreIndex?: number): void {
    invalidate();
    resumeIndex = restoreIndex;
    result.textContent = 'Digite para pesquisar';
    if (panel.hidden || !reader || !input.value.trim() || composing) return;
    result.textContent = 'Pesquisando…';
    queued = true;
    timer = window.setTimeout(() => { timer = undefined; void run(); }, 180);
  }
  function toggle(): void {
    if (!reader || !canOpen()) return;
    if (!panel.hidden) {
      hide();
      return;
    }
    panel.hidden = false;
    button.setAttribute('aria-expanded', 'true');
    schedule();
    input.focus();
    input.select();
  }
  function hide(): void {
    if (panel.hidden) return;
    invalidate();
    composing = false;
    panel.hidden = true;
    button.setAttribute('aria-expanded', 'false');
    button.focus({ preventScroll: true });
  }
  function onKey(event: KeyboardEvent): void {
    if (event.key === 'Escape' && !panel.hidden && canOpen() && !event.isComposing) {
      event.preventDefault();
      event.stopPropagation();
      hide();
    }
  }
  panel.addEventListener('keydown', onKey);
  input.addEventListener('input', () => schedule());
  input.addEventListener('compositionstart', () => { composing = true; invalidate(); });
  input.addEventListener('compositionend', () => { composing = false; schedule(); });
  input.addEventListener('keydown', event => {
    if (event.key !== 'Enter' || event.isComposing || composing) return;
    event.preventDefault();
    select(current + (event.shiftKey ? -1 : 1));
  });
  prev.addEventListener('click', () => select(current - 1));
  next.addEventListener('click', () => select(current + 1));
  close.addEventListener('click', hide);
  button.addEventListener('click', toggle);
  window.addEventListener('arkhmd-find', toggle);
  return {
    snapshot(): SearchView {
      return { query: input.value, open: !panel.hidden, current: resumeIndex ?? current };
    },
    attach(doc: Document, saved: SearchView = { query: '', open: false, current: -1 }) {
      invalidate();
      reader?.removeEventListener('keydown', onKey, true);
      reader = doc;
      reader.addEventListener('keydown', onKey, true);
      button.disabled = false;
      composing = false;
      input.value = saved.query;
      panel.hidden = !saved.open;
      button.setAttribute('aria-expanded', String(saved.open));
      // Restore highlights without moving the reading position or reopening details.
      schedule(saved.open ? saved.current : undefined);
    },
  };
}
