// Trusted presentation checkpoint: only opaque IDs and per-mille scroll values.
export type Position = [number, number];
export type RestoreStatus = 'loading' | 'ready' | 'saving' | 'saved' | 'load-error' | 'save-error' | 'policy-error';
export interface RestoreTransport {
  load(): Promise<unknown>;
  policy(enabled: boolean, positions: Position[]): Promise<void>;
  checkpoint(positions: Position[]): Promise<void>;
}
async function invoke(command: string, args?: Record<string, unknown>): Promise<unknown> {
  const apiPath = '../vendor/tauri/core.js';
  const api = await import(apiPath) as {invoke: (command: string, args?: Record<string, unknown>) => Promise<unknown>};
  return api.invoke(command, args);
}
const native: RestoreTransport = {
  load: () => invoke('get_session_restore'),
  async policy(enabled, positions) { await invoke('set_session_restore', {enabled, positions}); },
  async checkpoint(positions) { await invoke('checkpoint_session', {positions}); },
};
export function readRestore(value: unknown): {enabled: boolean; positions: Position[]} {
  if (!Array.isArray(value) || value.length !== 2 || typeof value[0] !== 'boolean' ||
      !Array.isArray(value[1]) || value[1].length > 64) throw new Error('Sessão salva inválida');
  const ids = new Set<number>();
  const positions: Position[] = [];
  for (const pair of value[1]) {
    if (!Array.isArray(pair) || pair.length !== 2 || !Number.isInteger(pair[0]) || pair[0] <= 0 ||
        pair[0] > 0xffffffff || ids.has(pair[0]) || !Number.isInteger(pair[1]) || pair[1] < 0 || pair[1] > 1000) {
      throw new Error('Posição salva inválida');
    }
    ids.add(pair[0]); positions.push([pair[0], pair[1]]);
  }
  return {enabled: value[0], positions};
}
export function readingProgress(top: number, extent: number): number {
  return extent > 0 && Number.isFinite(top) && Number.isFinite(extent)
    ? Math.round(Math.max(0, Math.min(1, top / extent)) * 1000) : 0;
}
export function restoreProgress(doc: Document, progress: number): void {
  const scroll = doc.scrollingElement;
  if (scroll) scroll.scrollTop = Math.max(0, scroll.scrollHeight - scroll.clientHeight) * progress / 1000;
}
// Serialize policy changes and checkpoints. The current full list is captured
// at submission; the Rust session rejects stale membership. Don't retry a
// failing unchanged payload in a loop; a new state or explicit retry can save.
export function createRestoreController(transport: RestoreTransport,
  capture: () => {positions: Position[]; active: number | null},
  display: (enabled: boolean, status: RestoreStatus) => void) {
  let enabled = false, ready = false, pending = false, started = false;
  let lastAttempt: string | undefined;
  let failedPolicy: boolean | undefined;
  async function initialize(): Promise<Position[]> {
    if (started) return [];
    started = true;
    display(false, 'loading');
    try {
      const value = readRestore(await transport.load());
      enabled = value.enabled; ready = true;
      display(enabled, 'ready');
      return enabled ? value.positions : [];
    } catch { display(false, 'load-error'); return []; }
  }
  async function update(value: boolean): Promise<void> {
    if (!ready || pending || enabled === value) return;
    const snapshot = capture();
    pending = true; display(enabled, 'saving');
    try {
      await transport.policy(value, snapshot.positions);
      enabled = value;
      failedPolicy = undefined;
      lastAttempt = value ? JSON.stringify(snapshot) : undefined;
      display(enabled, 'saved');
    } catch {
      failedPolicy = value;
      display(enabled, 'policy-error');
    }
    finally { pending = false; }
  }
  async function checkpoint(retry = false): Promise<void> {
    if (!ready || !enabled || pending || failedPolicy !== undefined) return;
    const snapshot = capture();
    const key = JSON.stringify(snapshot);
    if (!retry && key === lastAttempt) return;
    lastAttempt = key; pending = true; display(enabled, 'saving');
    try { await transport.checkpoint(snapshot.positions); display(enabled, 'saved'); }
    catch { display(enabled, 'save-error'); }
    finally { pending = false; }
  }
  async function retry(): Promise<void> {
    if (failedPolicy !== undefined) await update(failedPolicy);
    else await checkpoint(true);
  }
  return {initialize, update, checkpoint, retry};
}
export function createRestoreUI(capture: () => {positions: Position[]; active: number | null},
  transport: RestoreTransport = native) {
  const checkbox = document.querySelector<HTMLInputElement>('#session-restore-enabled')!;
  const status = document.querySelector<HTMLElement>('#session-restore-status')!;
  const retry = document.querySelector<HTMLButtonElement>('#session-restore-retry')!;
  const messages: Record<RestoreStatus, string> = {
    loading: 'Carregando preferência de sessão…',
    ready: 'Escolha se deseja retomar os documentos abertos ao iniciar.',
    saving: 'Salvando sessão…',
    saved: 'Sessão salva.',
    'load-error': 'Sessão indisponível. A preferência não pode ser alterada nesta execução.',
    'save-error': 'Não foi possível salvar a sessão. Tente novamente.',
    'policy-error': 'Não foi possível confirmar a preferência. A gravação periódica foi pausada; tente novamente.',
  };
  const controller = createRestoreController(transport, capture, (enabled, state) => {
    const disabled = state === 'loading' || state === 'saving' || state === 'load-error';
    const retryHidden = state !== 'policy-error' && (!enabled || state !== 'save-error');
    if ((disabled && document.activeElement === checkbox) || (retryHidden && document.activeElement === retry)) {
      document.querySelector<HTMLButtonElement>('#close-settings')?.focus({preventScroll: true});
    }
    checkbox.checked = enabled; checkbox.disabled = disabled;
    retry.hidden = retryHidden;
    status.textContent = state === 'saved' && !enabled ? 'Restauração desativada. Sessão salva removida.' : messages[state];
  });
  checkbox.addEventListener('change', () => { void controller.update(checkbox.checked); });
  retry.addEventListener('click', () => { void controller.retry(); });
  return controller;
}
