import { readRenderedDocument, type RenderedDocument } from './document.js';

export type DocumentEntry = [id: number, name: string];
export type SessionSnapshot = {
  entries: DocumentEntry[];
  active: number | null;
  name: string;
  rendered: RenderedDocument;
};

function validId(value: unknown): value is number {
  return typeof value === 'number' && Number.isInteger(value) && value > 0 && value <= 0xffffffff;
}

export function readSessionSnapshot(value: unknown): SessionSnapshot {
  if (!Array.isArray(value) || value.length !== 3 || !Array.isArray(value[0]) ||
      value[0].length > 64 || !Array.isArray(value[2]) || value[2].length !== 2 ||
      typeof value[2][0] !== 'string') throw new Error('Resposta inválida da sessão');
  const entries: DocumentEntry[] = [];
  const ids = new Set<number>();
  for (const entry of value[0]) {
    if (!Array.isArray(entry) || entry.length !== 2 || !validId(entry[0]) ||
        typeof entry[1] !== 'string' || ids.has(entry[0])) throw new Error('Documento inválido na sessão');
    ids.add(entry[0]);
    entries.push([entry[0], entry[1]]);
  }
  const active = value[1];
  if (active === null ? entries.length !== 0 : !validId(active) || !ids.has(active) ||
      entries.find(([id]) => id === active)?.[1] !== value[2][0]) {
    throw new Error('Seleção inválida da sessão');
  }
  return { entries, active, name: value[2][0], rendered: readRenderedDocument(value[2][1]) };
}

export async function requestSession(command: 'list_documents' | 'select_document' | 'close_document', id?: number): Promise<SessionSnapshot> {
  const apiPath = '../vendor/tauri/core.js';
  const { invoke } = await import(apiPath) as { invoke: (command: string, args?: { id: number }) => Promise<unknown> };
  return readSessionSnapshot(await invoke(command, id === undefined ? undefined : { id }));
}

type Heading = { label: string; className: string };
export function createDocumentsPanel(nav: HTMLElement, count: HTMLElement,
  select: (id: number, heading?: number, expand?: boolean) => void,
  close: (id: number) => void) {
  let entries: DocumentEntry[] = [];
  let active: number | null = null;
  let outline: HTMLElement | undefined;
  const headings = new Map<number, Heading[]>();
  const expanded = new Set<number>();
  let menu: number | null = null;

  function button(label: string, className: string, action: () => void): HTMLButtonElement {
    const result = document.createElement('button');
    result.type = 'button';
    result.className = className;
    result.textContent = label;
    result.addEventListener('click', action);
    return result;
  }
  function focusHeader(id: number | null): void {
    if (id !== null) nav.querySelector<HTMLButtonElement>(`#document-select-${id}`)?.focus({ preventScroll: true });
  }
  function render(): void {
    const scroll = nav.scrollTop;
    const fragment = document.createDocumentFragment();
    for (const [id, name] of entries) {
      const group = document.createElement('div');
      group.className = 'document-group';
      const row = document.createElement('div');
      row.className = 'document-row';
      row.classList.toggle('is-active', id === active);
      const isExpanded = expanded.has(id);
      const duplicate = entries.some(([other, label]) => other !== id && label === name);
      const label = duplicate ? `${name} (#${id})` : name;
      const bodyId = `document-outline-${id}`;
      const arrow = button(isExpanded ? '⌄' : '›', 'document-chevron', () => {
        if (!isExpanded && !headings.has(id) && id !== active) { select(id, undefined, true); return; }
        if (isExpanded) expanded.delete(id); else expanded.add(id);
        render();
        nav.querySelector<HTMLButtonElement>(`#document-chevron-${id}`)?.focus({ preventScroll: true });
      });
      arrow.id = `document-chevron-${id}`;
      arrow.setAttribute('aria-label', `${isExpanded ? 'Recolher' : 'Expandir'} sumário de ${label}`);
      arrow.setAttribute('aria-expanded', String(isExpanded));
      arrow.setAttribute('aria-controls', bodyId);
      const title = button(label, 'document-select', () => {
        if (id !== active) { select(id, undefined, !isExpanded); return; }
        if (isExpanded) expanded.delete(id); else expanded.add(id);
        render(); focusHeader(id);
      });
      title.id = `document-select-${id}`;
      title.title = label;
      title.dir = 'auto';
      if (id === active) title.setAttribute('aria-current', 'page');
      title.setAttribute('aria-expanded', String(isExpanded));
      title.setAttribute('aria-controls', bodyId);
      const more = button('⋮', 'document-more', () => {
        menu = menu === id ? null : id;
        render();
        nav.querySelector<HTMLButtonElement>(`#document-more-${id}`)?.focus({ preventScroll: true });
      });
      more.id = `document-more-${id}`;
      more.setAttribute('aria-label', `Opções de ${label}`);
      more.setAttribute('aria-expanded', String(menu === id));
      more.setAttribute('aria-controls', `document-actions-${id}`);
      row.append(arrow, title, more);
      group.append(row);
      const actions = document.createElement('div');
      actions.id = `document-actions-${id}`;
      actions.className = 'document-actions';
      actions.hidden = menu !== id;
      actions.append(button('Fechar documento', 'document-close', () => close(id)));
      group.append(actions);
      const body = document.createElement('div');
      body.id = bodyId;
      body.className = 'document-outline';
      body.hidden = !isExpanded;
      if (id === active && outline) body.append(outline);
      else for (const [index, heading] of (headings.get(id) ?? []).entries()) {
        body.append(button(heading.label, heading.className, () => select(id, index, true)));
      }
      if (!body.textContent?.trim()) {
        const empty = document.createElement('p');
        empty.className = 'document-empty';
        empty.textContent = 'Nenhum título neste documento';
        body.append(empty);
      }
      group.append(body);
      fragment.append(group);
    }
    if (!entries.length) {
      const empty = document.createElement('p');
      empty.className = 'document-empty';
      empty.textContent = 'Abra um arquivo Markdown para começar.';
      fragment.append(empty);
    }
    nav.replaceChildren(fragment);
    nav.scrollTop = scroll;
    count.textContent = entries.length === 1 ? '1 documento aberto' : `${entries.length} documentos abertos`;
  }
  document.addEventListener('click', event => {
    if (menu === null || event.composedPath().includes(nav)) return;
    // Do not rebuild the sidebar on an outside click; keep reader focus intact.
    nav.querySelector<HTMLElement>(`#document-actions-${menu}`)?.setAttribute('hidden', '');
    nav.querySelector<HTMLElement>(`#document-more-${menu}`)?.setAttribute('aria-expanded', 'false');
    menu = null;
  });
  nav.addEventListener('keydown', event => {
    if (event.key !== 'Escape' || menu === null) return;
    event.stopPropagation();
    event.preventDefault();
    const id = menu;
    menu = null;
    render();
    nav.querySelector<HTMLButtonElement>(`#document-more-${id}`)?.focus({ preventScroll: true });
  });
  return {
    update(snapshot: SessionSnapshot, nextOutline: HTMLElement | undefined, forceExpand?: boolean): void {
      if (active !== snapshot.active || forceExpand !== undefined) {
        if (snapshot.active !== null) {
          expanded.clear();
          if (forceExpand !== false) expanded.add(snapshot.active);
        }
      }
      entries = snapshot.entries;
      active = snapshot.active;
      outline = nextOutline;
      menu = null;
      const live = new Set(entries.map(([id]) => id));
      for (const id of headings.keys()) if (!live.has(id)) headings.delete(id);
      for (const id of expanded) if (!live.has(id)) expanded.delete(id);
      if (active !== null && outline) {
        headings.set(active, Array.from(outline.querySelectorAll<HTMLButtonElement>('.toc-entry'), item => ({
          label: item.textContent ?? '', className: item.className,
        })));
      }
      render();
    },
    focusHeader,
    focusHeading(index: number): boolean {
      const target = outline?.querySelectorAll<HTMLButtonElement>('.toc-entry')[index];
      if (!target?.isConnected || target.closest('[hidden]')) return false;
      target.focus({ preventScroll: true });
      return document.activeElement === target;
    },
    jump(index: number): void { outline?.querySelectorAll<HTMLButtonElement>('.toc-entry')[index]?.click(); },
  };
}
