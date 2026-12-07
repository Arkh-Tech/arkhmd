// Presentation only: Rust validates and persists the finite opt-in preference.
export interface ReloadPreferenceTransport {
  load(): Promise<unknown>;
  save(automatic: boolean): Promise<void>;
}
const nativePreference: ReloadPreferenceTransport = {
  async load() {
    const apiPath = '../vendor/tauri/core.js';
    const {invoke} = await import(apiPath) as {invoke: (command: string) => Promise<unknown>};
    return invoke('get_auto_reload');
  },
  async save(automatic) {
    const apiPath = '../vendor/tauri/core.js';
    const {invoke} = await import(apiPath) as {invoke: (command: string, args: {automatic: boolean}) => Promise<unknown>};
    await invoke('set_auto_reload', {automatic});
  },
};

export type ReloadPreferenceStatus = 'loading' | 'ready' | 'saving' | 'saved' | 'load-error' | 'save-error';
export function createReloadPreference(transport: ReloadPreferenceTransport,
  apply: (automatic: boolean) => void, display: (automatic: boolean, status: ReloadPreferenceStatus) => void) {
  let automatic = false;
  let ready = false;
  let started = false;
  let pending = false;
  async function initialize(): Promise<void> {
    if (started) return;
    started = true;
    display(false, 'loading');
    try {
      const value = await transport.load();
      if (typeof value !== 'boolean') throw new Error('Preferência inválida');
      automatic = value;
      ready = true;
      apply(automatic);
      display(automatic, 'ready');
    } catch { display(false, 'load-error'); }
  }
  async function update(value: boolean): Promise<void> {
    if (!ready || pending || value === automatic) return;
    pending = true;
    display(automatic, 'saving');
    try {
      await transport.save(value);
      automatic = value;
      apply(automatic);
      display(automatic, 'saved');
    } catch { display(automatic, 'save-error'); }
    finally { pending = false; }
  }
  return {initialize, update};
}

export function createReloadPreferenceUI(apply: (automatic: boolean) => void,
  transport: ReloadPreferenceTransport = nativePreference) {
  const checkbox = document.querySelector<HTMLInputElement>('#auto-reload-enabled')!;
  const message = document.querySelector<HTMLElement>('#auto-reload-status')!;
  const messages: Record<ReloadPreferenceStatus, string> = {
    loading: 'Carregando preferência de recarga…',
    ready: 'A preferência será aplicada após salvar a alteração.',
    saving: 'Salvando preferência de recarga…',
    saved: 'Preferência de recarga salva.',
    'load-error': 'Preferência indisponível. Recarga manual mantida.',
    'save-error': 'Não foi possível salvar. A preferência anterior foi mantida; tente novamente.',
  };
  const controller = createReloadPreference(transport, apply, (automatic, state) => {
    checkbox.checked = automatic;
    const disabled = state === 'loading' || state === 'saving' || state === 'load-error';
    if (disabled && document.activeElement === checkbox) {
      document.querySelector<HTMLButtonElement>('#close-settings')?.focus({preventScroll: true});
    }
    checkbox.disabled = disabled;
    message.textContent = messages[state];
  });
  checkbox.addEventListener('change', () => { void controller.update(checkbox.checked); });
  return controller;
}
