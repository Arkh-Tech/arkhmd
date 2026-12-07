export type GraphicsMode = 'system' | 'dmabuf' | 'compositing';
export type GraphicsStatus = { supported: boolean; active: GraphicsMode | 'custom'; saved: GraphicsMode | null; override: boolean };
export function isGraphicsMode(value: unknown): value is GraphicsMode {
  return value === 'system' || value === 'dmabuf' || value === 'compositing';
}
export function readGraphics(value: unknown): GraphicsStatus {
  if (!Array.isArray(value) || value.length !== 4 || typeof value[0] !== 'boolean' ||
      !(isGraphicsMode(value[1]) || value[1] === 'custom') ||
      !(value[2] === null || isGraphicsMode(value[2])) || typeof value[3] !== 'boolean') {
    throw new Error('Perfil gráfico inválido');
  }
  return { supported: value[0], active: value[1], saved: value[2], override: value[3] };
}
export interface GraphicsTransport {
  load(): Promise<unknown>;
  save(mode: GraphicsMode): Promise<void>;
}
export const nativeGraphics: GraphicsTransport = {
  async load() {
    const apiPath = '../vendor/tauri/core.js';
    const { invoke } = await import(apiPath) as { invoke: (command: string) => Promise<unknown> };
    return invoke('get_graphics');
  },
  async save(mode) {
    const apiPath = '../vendor/tauri/core.js';
    const { invoke } = await import(apiPath) as { invoke: (command: string, args: { mode: GraphicsMode }) => Promise<unknown> };
    await invoke('save_graphics', { mode });
  },
};
const labels: Record<GraphicsMode | 'custom', string> = {
  system: 'Padrão do sistema', dmabuf: 'Compatibilidade DMA-BUF',
  compositing: 'Compatibilidade avançada', custom: 'Ambiente personalizado',
};

// Explicit apply for restart-only settings; independent of live theme/zoom.
export function createGraphicsUI(transport: GraphicsTransport = nativeGraphics) {
  const group = document.querySelector<HTMLFieldSetElement>('#graphics-options')!;
  const radios = Array.from(group.querySelectorAll<HTMLInputElement>('input[name="graphics-mode"]'));
  const apply = document.querySelector<HTMLButtonElement>('#graphics-apply')!;
  const active = document.querySelector<HTMLElement>('#graphics-active')!;
  const saved = document.querySelector<HTMLElement>('#graphics-saved')!;
  const message = document.querySelector<HTMLElement>('#graphics-status')!;
  let state: GraphicsStatus | undefined;
  let pending = false;
  let started = false;

  function sync(): void {
    const disabled = !state?.supported || pending;
    // Disabling the focused Apply button can move focus to body and break Esc/Tab.
    if (disabled && (document.activeElement === apply || group.contains(document.activeElement))) {
      document.querySelector<HTMLButtonElement>('#close-settings')?.focus({ preventScroll: true });
    }
    group.disabled = disabled;
    apply.disabled = disabled;
    if (!state?.supported) return;
    active.textContent = labels[state.active];
    saved.textContent = state.saved ? labels[state.saved] : 'Herdado da inicialização';
  }
  async function initialize(): Promise<void> {
    if (started) return;
    started = true;
    try {
      state = readGraphics(await transport.load());
      if (!state.supported) {
        message.textContent = 'Perfis gráficos disponíveis somente no Linux.';
        return;
      }
      const selected = state.saved ?? (state.active === 'custom' ? 'system' : state.active);
      for (const radio of radios) radio.checked = radio.value === selected;
      message.textContent = state.override ? 'Modo de recuperação ativo. Reinicie sem ARKHMD_GRAPHICS_OVERRIDE para usar a preferência salva.' :
        state.saved && state.saved !== state.active ? 'Perfil salvo difere do ambiente atual. Feche e abra novamente o aplicativo.' :
        'O perfil só será aplicado após fechar completamente e reabrir o aplicativo.';
    } catch {
      message.textContent = 'Perfil gráfico indisponível. Nenhuma configuração será sobrescrita.';
    } finally {
      sync();
    }
  }
  async function save(): Promise<void> {
    if (!state?.supported || pending) return;
    const mode = radios.find(radio => radio.checked)?.value;
    if (!isGraphicsMode(mode)) return;
    pending = true;
    sync();
    message.textContent = 'Salvando perfil gráfico…';
    try {
      await transport.save(mode);
      state = { ...state, saved: mode };
      message.textContent = state.override ? 'Perfil salvo. Reinicie sem ARKHMD_GRAPHICS_OVERRIDE para aplicá-lo.' :
        'Perfil salvo. Feche completamente e abra novamente o ArkhMD para aplicá-lo.';
    } catch {
      message.textContent = 'Não foi possível salvar o perfil gráfico. Tente novamente.';
    } finally {
      pending = false;
      sync();
    }
  }
  apply.addEventListener('click', () => { void save(); });
  sync();
  return { initialize };
}
