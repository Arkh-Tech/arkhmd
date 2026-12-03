export const themes = ['arkh-dark', 'arkh-light', 'charm-dark', 'charm-light'] as const;
export type Theme = (typeof themes)[number];

export function isTheme(value: string): value is Theme {
  return (themes as readonly string[]).includes(value);
}

export function applyTheme(root: HTMLElement, value: string): boolean {
  if (!isTheme(value)) return false;
  root.dataset.theme = value;
  return true;
}
