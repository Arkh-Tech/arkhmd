import { isTheme, type Theme } from './themes.js';

export type Preferences = Readonly<{ theme: Theme; zoom: number }>;
export type PreferenceStatus = 'loading' | 'ready' | 'saving' | 'saved' | 'load-error' | 'save-error';
export interface PreferenceTransport {
  load(): Promise<unknown>;
  save(value: Preferences): Promise<void>;
}

export function readPreferences(value: unknown): Preferences {
  if (!Array.isArray(value) || value.length !== 2 || typeof value[0] !== 'string' ||
      !isTheme(value[0]) || typeof value[1] !== 'number' || !Number.isInteger(value[1]) ||
      value[1] < 80 || value[1] > 160 || (value[1] - 80) % 10 !== 0) {
    throw new Error('Preferências inválidas');
  }
  return { theme: value[0], zoom: value[1] };
}

export const nativePreferences: PreferenceTransport = {
  async load() {
    const apiPath = '../vendor/tauri/core.js';
    const { invoke } = await import(apiPath) as { invoke: (command: string) => Promise<unknown> };
    return invoke('get_settings');
  },
  async save(value) {
    const apiPath = '../vendor/tauri/core.js';
    const { invoke } = await import(apiPath) as { invoke: (command: string, args: Preferences) => Promise<unknown> };
    await invoke('save_settings', { theme: value.theme, zoom: value.zoom });
  },
};

function equal(a: Preferences | undefined, b: Preferences): boolean {
  return a?.theme === b.theme && a.zoom === b.zoom;
}

// Only the trusted parent uses this coordinator. Rust owns validation and storage.
// One write in flight, retaining only the newest desired snapshot.
export function createPreferences(transport: PreferenceTransport, apply: (value: Preferences) => void,
  report: (status: PreferenceStatus) => void) {
  let ready = false;
  let started = false;
  let running = false;
  let acknowledged: Preferences | undefined;
  let desired: Preferences | undefined;

  async function initialize(): Promise<void> {
    if (started) return;
    started = true;
    report('loading');
    try {
      const value = readPreferences(await transport.load());
      apply(value); // Changes during restore must never write defaults back.
      acknowledged = value;
      desired = value;
      ready = true;
      report('ready');
    } catch {
      // Keep the session usable, but do not overwrite an unreadable/future file.
      report('load-error');
    }
  }

  async function flush(): Promise<void> {
    if (!ready || running || !desired || equal(acknowledged, desired)) return;
    running = true;
    report('saving');
    try {
      while (desired && !equal(acknowledged, desired)) {
        const target = desired;
        try {
          await transport.save(target);
          acknowledged = target;
        } catch {
          // An IPC error can leave the actual disk state unknown.
          acknowledged = undefined;
          if (equal(desired, target)) {
            report('save-error');
            return;
          }
          // A newer explicit change arrived while the failed write was pending.
        }
      }
      report('saved');
    } finally {
      running = false;
    }
  }

  function update(theme: string, zoom: number): void {
    if (!ready) return;
    desired = readPreferences([theme, zoom]);
    void flush();
  }

  return { initialize, update, retry: () => { void flush(); } };
}
