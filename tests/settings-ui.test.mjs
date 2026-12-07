import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { themes } from '../dist/components/themes.js';
const read = path => readFileSync(new URL(`../${path}`, import.meta.url), 'utf8');

test('settings dialog offers only existing themes and finite zoom choices', () => {
  const html = read('src/index.html');
  const css = read('src/styles.css');
  assert.match(html, /id="open-settings"[^>]*aria-haspopup="dialog"[^>]*aria-controls="settings-modal"/);
  assert.match(html, /id="settings-modal"[^>]*hidden/);
  assert.deepEqual([...html.matchAll(/name="settings-theme" value="([^"]+)"/g)].map(m => m[1]), [...themes]);
  assert.match(html, /id="settings-zoom" type="range" min="80" max="160" step="10" value="100"/);
  for (const theme of themes) assert.ok(css.includes(`[data-preview-theme="${theme}"]`));
  for (let zoom = 80; zoom <= 160; zoom += 10) assert.ok(css.includes(`[data-preview-zoom="${zoom}"]`));
  assert.match(html, /id="preferences-status" role="status"/);
});

test('settings uses shared presentation controllers and protects modal interaction', () => {
  const main = read('src/main.ts');
  const ui = read('src/components/settings-ui.ts');
  assert.match(main, /const modalOpen = \(\) => !aboutModal.hidden \|\| !settingsModal.hidden/);
  assert.match(main, /createSearch\(\(\) => !modalOpen\(\) && !busy/);
  assert.match(main, /createZoom\(\(\) => !modalOpen\(\) && !busy/);
  assert.match(main, /createSettingsUI\(\{[\s\S]*?setTheme,[\s\S]*?setZoom: zoom.setValue,[\s\S]*?onClose: drainNativeEvents/);
  assert.match(main, /function drainNativeEvents\(\): void \{\s*if \(busy \|\| modalOpen\(\)\) return/);
  assert.match(ui, /element.inert = true/);
  assert.match(ui, /element.inert = false/);
  assert.match(ui, /event.key === 'Escape'/);
  assert.match(ui, /event.key === 'Tab'/);
  assert.match(ui, /previousFocus \?\? opener/);
  assert.doesNotMatch(ui, /invoke\(|localStorage|sessionStorage|innerHTML|\.style\./);
});
