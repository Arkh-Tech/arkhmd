import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
const read = path => readFileSync(new URL(`../${path}`, import.meta.url), 'utf8');
const css = read('src/viewer.css');
const renderer = read('src-tauri/src/renderer/mod.rs');
const fixture = read('src-tauri/examples/rich-content-check.md');

test('rich content uses the existing keyboard-focusable table scroll region and native semantics', () => {
  const document = read('src/components/document.ts');
  assert.match(document, /querySelectorAll\('table'\)/);
  assert.match(document, /wrapper\.tabIndex = 0/);
  assert.match(document, /wrapper\.append\(table\)/);
  assert.match(css, /\.table-scroll\s*\{[^}]*max-inline-size: 100%[^}]*overflow-x: auto/);
  assert.match(css, /thead th\s*\{[^}]*border-bottom/);
  assert.match(css, /tfoot td, tfoot th\s*\{[^}]*border-top/);
  assert.match(css, /caption\s*\{[^}]*caption-side: top/);
  assert.match(css, /\.md-text-align-right\s*\{ text-align: right; \}/);
  assert.match(css, /#markdown-content\s*\{ max-width:/);
  assert.doesNotMatch(css, /^article\s*\{/m);
});

test('list tasks remain inert and existing disclosure, alerts and security are preserved', () => {
  assert.match(renderer, /Event::TaskListMarker\(true\) => Event::Text\("☑ "/);
  assert.match(renderer, /Event::TaskListMarker\(false\) => Event::Text\("☐ "/);
  assert.match(css, /li::marker\s*\{ color: var\(--reader-accent-text\); \}/);
  assert.match(css, /details\[open\] > summary\s*\{/);
  assert.match(css, /blockquote:not\(:is\(\.markdown-alert-note,/);
  assert.match(read('src/viewer.html'), /script-src 'none'/);
  assert.doesNotMatch(css, /url\s*\(/i);
  for (const value of ['[x]', '[ ]', '<caption>', '<tfoot>', 'rowspan', '<dl>', '<kbd>', '<details open>', '<article>', '[!TIP]']) {
    assert.ok(fixture.includes(value), `missing fixture ${value}`);
  }
});

function luminance(hex) {
  const expanded = hex.length === 3 ? [...hex].map(x => x + x).join('') : hex;
  return expanded.match(/../g).map(x => parseInt(x, 16) / 255)
    .map(x => x <= 0.04045 ? x / 12.92 : ((x + 0.055) / 1.055) ** 2.4)
    .reduce((sum, v, i) => sum + v * [0.2126, 0.7152, 0.0722][i], 0);
}

test('table text, captions, list markers and disclosure colors have readable theme contrast', () => {
  for (const theme of ['arkh-dark', 'arkh-light', 'charm-dark', 'charm-light']) {
    const palette = read(`src/themes/${theme}.css`);
    const color = name => luminance(palette.match(new RegExp(`--${name}:#([0-9a-f]+)`, 'i'))[1]);
    for (const [fg, bg] of [['text','raised'], ['text','surface'], ['muted','bg'], ['muted','surface'], ['accent','bg'], ['accent','surface']]) {
      const a = color(fg), b = color(bg);
      assert.ok((Math.max(a,b)+0.05)/(Math.min(a,b)+0.05) >= 4.5, `${theme}: ${fg}/${bg}`);
    }
  }
});
