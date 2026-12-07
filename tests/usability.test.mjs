import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
const read = name => readFileSync(new URL(`../${name}`, import.meta.url), 'utf8');

test('main window explicitly disables the developer inspector without blocking context menus', () => {
  const config = JSON.parse(read('src-tauri/tauri.conf.json'));
  assert.equal(config.app.windows.find(window => window.label === 'main').devtools, false);
  assert.doesNotMatch(read('src-tauri/Cargo.toml'), /["']devtools["']/);
  assert.doesNotMatch(read('src/main.ts'), /contextmenu/);
  assert.match(read('src/main.ts'), /setAttribute\('sandbox', 'allow-same-origin'\)/);
});

test('source wiring restores topic focus after cross-document navigation and busy state', () => {
  const main = read('src/main.ts');
  const panel = read('src/components/documents.ts');
  assert.match(main, /documents\.jump\(heading\);\s*focusHeading = heading/);
  assert.match(main, /setBusy\(false\);\s*if \(!busy\) \{[\s\S]*?!documents\.focusHeading\(focusHeading\)\) documents\.focusHeader\(focusId\)/);
  assert.match(panel, /focusHeading\(index: number\): boolean/);
  assert.match(panel, /!target\?\.isConnected \|\| target\.closest\('\[hidden\]'\)/);
  assert.match(panel, /target\.focus\(\{ preventScroll: true \}\)/);
});

test('document count announces changes and outline focus stays inside scrollport', () => {
  assert.match(read('src/index.html'), /id="toc-count"[^>]*role="status"[^>]*aria-live="polite"/);
  assert.match(read('src/index.html'), /id="zoom-in"[^>]*aria-keyshortcuts="Control\+= Meta\+="/);
  assert.match(read('src/styles.css'), /#toc button:focus-visible\s*\{[^}]*outline-offset:\s*-2px/);
});
