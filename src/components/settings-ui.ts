import { isTheme, type Theme } from './themes.js';

interface SettingsPresentation {
  theme(): string;
  setTheme(value: Theme): void;
  zoom(): number;
  setZoom(value: number): boolean;
  canOpen(): boolean;
  onClose(): void;
}

// Trusted parent only. Persistence is coordinated by main.ts.
export function createSettingsUI(options: SettingsPresentation) {
  const opener = document.querySelector<HTMLButtonElement>('#open-settings')!;
  const modal = document.querySelector<HTMLElement>('#settings-modal')!;
  const closeIcon = document.querySelector<HTMLButtonElement>('#close-settings-icon')!;
  const closeButton = document.querySelector<HTMLButtonElement>('#close-settings')!;
  const categories = Array.from(modal.querySelectorAll<HTMLButtonElement>('[data-settings-section]'));
  const sections = categories.map(button => document.getElementById(button.getAttribute('aria-controls')!)!);
  const radios = Array.from(modal.querySelectorAll<HTMLInputElement>('input[name="settings-theme"]'));
  const range = modal.querySelector<HTMLInputElement>('#settings-zoom')!;
  const output = modal.querySelector<HTMLOutputElement>('#settings-zoom-value')!;
  const preview = modal.querySelector<HTMLElement>('.settings-reading-preview')!;
  const reset = modal.querySelector<HTMLButtonElement>('#settings-reset-zoom')!;
  const background = Array.from(document.querySelectorAll<HTMLElement>('.toolbar, .workspace, .statusbar'));
  let previousFocus: HTMLElement | null = null;

  function selectCategory(index: number): void {
    categories.forEach((button, i) => button.setAttribute('aria-pressed', String(i === index)));
    sections.forEach((section, i) => { section.hidden = i !== index; });
  }

  function sync(): void {
    for (const radio of radios) radio.checked = radio.value === options.theme();
    const value = String(options.zoom());
    range.value = value;
    output.value = `${value}%`;
    preview.dataset.previewZoom = value;
  }

  function open(): void {
    if (!modal.hidden || !options.canOpen()) return;
    previousFocus = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    sync();
    modal.hidden = false;
    for (const element of background) element.inert = true;
    closeIcon.focus({ preventScroll: true });
  }

  function close(): void {
    if (modal.hidden) return;
    modal.hidden = true;
    for (const element of background) element.inert = false;
    (previousFocus ?? opener).focus({ preventScroll: true });
    previousFocus = null;
    options.onClose();
  }

  opener.addEventListener('click', open);
  closeButton.addEventListener('click', close);
  closeIcon.addEventListener('click', close);
  categories.forEach((button, index) => button.addEventListener('click', () => selectCategory(index)));
  for (const radio of radios) radio.addEventListener('change', () => {
    if (modal.hidden || !radio.checked || !isTheme(radio.value)) return;
    options.setTheme(radio.value);
    sync();
  });
  range.addEventListener('input', () => {
    if (modal.hidden) return;
    options.setZoom(range.valueAsNumber);
    sync();
  });
  reset.addEventListener('click', () => {
    if (modal.hidden) return;
    options.setZoom(100);
    sync();
  });
  modal.addEventListener('click', event => { if (event.target === modal) close(); });
  modal.addEventListener('keydown', event => {
    if (event.key === 'Escape') {
      event.preventDefault();
      close();
    } else if (event.key === 'Tab') {
      // Native radio arrows stay available; only the checked radio is a Tab stop.
      const stops = Array.from(modal.querySelectorAll<HTMLElement>('button, input')).filter(control =>
        !control.closest('[hidden]') && !control.matches(':disabled') &&
        (!(control instanceof HTMLInputElement) || control.type !== 'radio' || control.checked));
      const index = stops.indexOf(document.activeElement as HTMLElement);
      const next = index < 0 ? (event.shiftKey ? stops.length - 1 : 0) :
        (index + (event.shiftKey ? -1 : 1) + stops.length) % stops.length;
      event.preventDefault();
      stops[next]?.focus();
    }
  });
  return { sync };
}
