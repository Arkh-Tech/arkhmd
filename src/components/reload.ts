// Presentation and scheduling only. Rust owns the path, stamp and fresh read.
import { readSessionSnapshot, type SessionSnapshot } from './documents.js';
export type ChangeStatus = 'unchanged' | 'changed' | 'unavailable';
export function readChangeStatus(value: unknown): ChangeStatus {
  if (value !== 'unchanged' && value !== 'changed' && value !== 'unavailable') {
    throw new Error('Resposta inválida de verificação');
  }
  return value;
}
async function invoke(command: 'check_document_change' | 'reload_document' | 'auto_reload_document', id: number): Promise<unknown> {
  const apiPath = '../vendor/tauri/core.js';
  const api = await import(apiPath) as {invoke: (command: string, args: {id: number}) => Promise<unknown>};
  return api.invoke(command, {id});
}
export async function requestReload(id: number): Promise<SessionSnapshot> {
  return readSessionSnapshot(await invoke('reload_document', id));
}

export async function requestAutoReload(id: number): Promise<SessionSnapshot | null> {
  const result = await invoke('auto_reload_document', id);
  return result === null ? null : readSessionSnapshot(result);
}

// One outstanding check. A result from an earlier selection/reload is discarded.
export function createChangeMonitor(check: (id: number) => Promise<unknown>, allowed: () => boolean,
  display: (status: ChangeStatus) => void) {
  let active: number | null = null;
  let revision = 0;
  let checking = false;
  let current: ChangeStatus = 'unchanged';
  let ignored = false;
  function publish(): void { display(ignored ? 'unchanged' : current); }
  return {
    setActive(id: number | null, reset = false): void {
      if (id === active && !reset) return;
      active = id;
      revision++;
      current = 'unchanged';
      ignored = false;
      publish();
    },
    ignore(): void { ignored = true; publish(); },
    async poll(): Promise<void> {
      if (active === null || checking || !allowed()) return;
      const id = active;
      const started = revision;
      checking = true;
      try {
        const result = readChangeStatus(await check(id));
        if (revision !== started || !allowed()) return;
        if (result !== current) ignored = false;
        if (result !== current) { current = result; publish(); }
      } catch {
        // A transient transport error is not evidence of a missing file.
      } finally { checking = false; }
    },
  };
}

export function createReloadUI(reload: (id: number) => void, allowed: () => boolean,
  check: (id: number) => Promise<unknown> = id => invoke('check_document_change', id),
  autoReload?: (id: number) => void) {
  const button = document.querySelector<HTMLButtonElement>('#reload-document')!;
  const banner = document.querySelector<HTMLElement>('#reload-banner')!;
  const message = document.querySelector<HTMLElement>('#reload-message')!;
  const confirm = document.querySelector<HTMLButtonElement>('#reload-confirm')!;
  const ignore = document.querySelector<HTMLButtonElement>('#reload-ignore')!;
  let active: number | null = null;
  let automatic = false;
  const monitor = createChangeMonitor(check,
    () => allowed() && !document.hidden, state => {
      banner.hidden = state === 'unchanged';
      message.textContent = state === 'changed'
        ? 'Documento alterado externamente. Recarregue para ver a nova versão.'
        : state === 'unavailable' ? 'Arquivo indisponível ou fora dos limites. A versão aberta foi preservada.' : '';
      // Called only on status transitions. A failed/declined auto reload leaves
      // the manual notice visible instead of retrying indefinitely.
      if (state === 'changed' && automatic && active !== null && allowed()) autoReload?.(active);
    });
  function action(): void { if (active !== null && allowed()) reload(active); }
  button.addEventListener('click', action);
  confirm.addEventListener('click', action);
  ignore.addEventListener('click', () => {
    if (!allowed()) return;
    monitor.ignore();
    button.focus({preventScroll: true});
  });
  let timer: number | undefined;
  function syncTimer(): void {
    if (active === null || document.hidden) {
      if (timer !== undefined) window.clearInterval(timer);
      timer = undefined;
    } else if (timer === undefined) {
      timer = window.setInterval(() => void monitor.poll(), 3000);
    }
  }
  document.addEventListener('visibilitychange', syncTimer);
  return {
    setActive(id: number | null, reset = false): void {
      active = id;
      button.hidden = id === null;
      monitor.setActive(id, reset);
      syncTimer();
    },
    setAutomatic(enabled: boolean): void {
      if (automatic === enabled) return;
      automatic = enabled;
      monitor.setActive(active, true);
    },
    manualRequired(): void {
      if (active === null) return;
      banner.hidden = false;
      message.textContent = 'Recarga automática não realizada. Recarregue manualmente; a versão aberta foi preservada.';
    },
    setBusy(busy: boolean): void { button.disabled = confirm.disabled = ignore.disabled = busy; },
    focus(): void { if (!button.hidden && !button.disabled) button.focus({preventScroll: true}); },
  };
}
