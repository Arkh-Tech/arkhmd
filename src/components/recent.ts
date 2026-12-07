export type RecentEntry = [id: number, name: string, parent: string];
export type RecentSnapshot = { enabled: boolean; entries: RecentEntry[]; recordFailed: boolean };

export function readRecent(value: unknown): RecentSnapshot {
  if (!Array.isArray(value) || value.length !== 3 || typeof value[0] !== 'boolean' ||
      typeof value[2] !== 'boolean' || !Array.isArray(value[1]) || value[1].length > 20 || (!value[0] && value[1].length)) {
    throw new Error('Resposta inválida do histórico');
  }
  const entries: RecentEntry[] = [];
  const ids = new Set<number>();
  for (const row of value[1]) {
    if (!Array.isArray(row) || row.length !== 3 || typeof row[0] !== 'number' ||
        !Number.isInteger(row[0]) || row[0] <= 0 || row[0] > 0xffffffff || ids.has(row[0]) ||
        typeof row[1] !== 'string' || !row[1] || row[1].length > 1024 ||
        typeof row[2] !== 'string' || row[2].length > 4096) throw new Error('Entrada inválida do histórico');
    ids.add(row[0]);
    entries.push([row[0], row[1], row[2]]);
  }
  return { enabled: value[0], entries, recordFailed: value[2] };
}

export async function recentInvoke(command: 'get_recent' | 'open_recent' | 'remove_recent' | 'clear_recent' | 'set_recent_enabled', args?: {id: number} | {enabled: boolean}): Promise<unknown> {
  const apiPath = '../vendor/tauri/core.js';
  const { invoke } = await import(apiPath) as { invoke: (command: string, args?: object) => Promise<unknown> };
  return invoke(command, args);
}

export function createRecentUI(open: (id: number) => void, canOpen: () => boolean, transport = recentInvoke) {
  const panel = document.querySelector<HTMLElement>('#recent-panel')!;
  const list = document.querySelector<HTMLUListElement>('#recent-list')!;
  const clear = document.querySelector<HTMLButtonElement>('#recent-clear')!;
  const enabled = document.querySelector<HTMLInputElement>('#recent-enabled')!;
  const settingsClear = document.querySelector<HTMLButtonElement>('#settings-recent-clear')!;
  const status = document.querySelector<HTMLElement>('#recent-status')!;
  const settingsStatus = document.querySelector<HTMLElement>('#settings-recent-status')!;
  let snapshot: RecentSnapshot | undefined;
  let pending = false;
  let refreshQueued = false;
  let readerBusy = false;
  let revision = 0;
  function say(message: string): void {
    status.textContent = message;
    settingsStatus.textContent = message;
  }
  function controls(): void {
    enabled.disabled = pending || !snapshot;
    if (snapshot) enabled.checked = snapshot.enabled;
    clear.disabled = settingsClear.disabled = pending || readerBusy || !snapshot?.entries.length;
    list.inert = pending || readerBusy;
  }
  function render(): void {
    const focused = document.activeElement as HTMLElement | null;
    const hadFocus = !!focused && list.contains(focused);
    const focusId = focused?.dataset.recentId;
    const focusKind = focused?.className;
    list.replaceChildren();
    for (const [id, name, parent] of snapshot?.entries ?? []) {
      const row = document.createElement('li');
      row.className = 'recent-row';
      const action = document.createElement('button');
      action.type = 'button'; action.className = 'recent-open'; action.dataset.recentId = String(id);
      const title = document.createElement('strong'); title.textContent = name; title.dir = 'auto';
      const subtitle = document.createElement('small'); subtitle.textContent = parent; subtitle.dir = 'auto';
      action.title = `${name} — ${parent}`;
      action.append(title, subtitle);
      action.addEventListener('click', () => { if (!pending && canOpen()) open(id); });
      const remove = document.createElement('button');
      remove.type = 'button'; remove.className = 'recent-remove'; remove.dataset.recentId = String(id);
      remove.textContent = '×'; remove.title = `Remover ${name} do histórico`;
      remove.setAttribute('aria-label', remove.title);
      remove.addEventListener('click', () => { if (canOpen()) void mutate('remove_recent', { id }); });
      row.append(action, remove); list.append(row);
    }
    controls();
    if (hadFocus && !panel.hidden && !readerBusy) {
      const buttons = Array.from(list.querySelectorAll<HTMLButtonElement>('button'));
      (buttons.find(b => b.dataset.recentId === focusId && b.className === focusKind) ?? buttons[0] ?? document.querySelector<HTMLButtonElement>('#open-document'))?.focus({preventScroll: true});
    }
  }
  function describe(): void {
    if (snapshot?.recordFailed) { say('Não foi possível registrar uma abertura recente. O documento foi preservado.'); return; }
    say(!snapshot?.enabled ? 'Histórico desativado.' : snapshot.entries.length ? `${snapshot.entries.length} de 20 documentos recentes.` : 'Nenhum documento recente.');
  }
  async function refresh(): Promise<void> {
    if (pending) { refreshQueued = true; return; }
    const ticket = ++revision;
    try {
      const next = readRecent(await transport('get_recent'));
      if (ticket !== revision) return;
      snapshot = next; render(); describe();
    } catch {
      if (ticket !== revision) return;
      snapshot = undefined; render(); say('Histórico indisponível. Os documentos continuam acessíveis pelo botão Abrir.');
    }
  }
  async function mutate(command: 'remove_recent' | 'clear_recent' | 'set_recent_enabled', args?: {id: number} | {enabled: boolean}): Promise<void> {
    if (pending || !snapshot || readerBusy) return;
    revision++;
    pending = true;
    const focused = document.activeElement as HTMLElement | null;
    const wasSettings = !!focused?.closest('#settings-modal');
    controls();
    const safeFocus = wasSettings ? document.querySelector<HTMLButtonElement>('#close-settings') : document.querySelector<HTMLButtonElement>('#open-document');
    safeFocus?.focus({preventScroll: true});
    say('Salvando histórico…');
    try {
      snapshot = readRecent(await transport(command, args));
      describe();
    } catch {
      say('Não foi possível salvar o histórico. Tente novamente.');
    } finally {
      pending = false;
      render();
      if (document.activeElement === safeFocus && wasSettings && !document.querySelector<HTMLElement>('#settings-modal')!.hidden) {
        (focused && !focused.matches(':disabled') ? focused : enabled).focus({preventScroll: true});
      } else if (document.activeElement === safeFocus && !panel.hidden && !readerBusy && canOpen() && focused && list.contains(focused) === false && focused.dataset.recentId) {
        list.querySelector<HTMLButtonElement>('button')?.focus({preventScroll: true});
      }
      if (refreshQueued) { refreshQueued = false; void refresh(); }
    }
  }
  clear.addEventListener('click', () => { if (canOpen()) void mutate('clear_recent'); });
  settingsClear.addEventListener('click', () => void mutate('clear_recent'));
  enabled.addEventListener('change', () => { const value = enabled.checked; void mutate('set_recent_enabled', {enabled: value}); });
  return {
    refresh,
    setWelcome(value: boolean): void { panel.hidden = !value; },
    setBusy(value: boolean): void { readerBusy = value; controls(); },
  };
}
