import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
const read = path => readFileSync(new URL(`../${path}`, import.meta.url), 'utf8');
const renderer = read('src-tauri/src/renderer/mod.rs');
const security = read('src-tauri/src/renderer/security.rs');
const css = read('src/viewer.css');

test('syntax coloring is pinned, bounded and sanitized before presentation', () => {
  assert.match(read('src-tauri/Cargo.toml'), /syntect = \{ version = "=5\.3\.0", default-features = false, features = \["default-syntaxes", "regex-fancy"\] \}/);
  assert.match(renderer, /html::push_html\(\s*&mut output,\s*highlight::color_blocks\(events\)\s*,?\s*\);\s*security::sanitize\(\s*&output,\s*images,\s*remote\s*,?\s*\)/);
  assert.match(security, /"class" if tag == "span" && super::highlight::allowed_class\(value\)/);
  assert.match(read('src/viewer.html'), /script-src 'none'/);
});

function luminance(hex) {
  const rgb = hex.match(/\w\w/g).map(x => parseInt(x, 16) / 255)
    .map(x => x <= 0.04045 ? x / 12.92 : ((x + 0.055) / 1.055) ** 2.4);
  return rgb[0] * 0.2126 + rgb[1] * 0.7152 + rgb[2] * 0.0722;
}
test('all four syntax palettes meet 4.5:1 against their code surface', () => {
  for (const theme of ['arkh-dark', 'arkh-light', 'charm-dark', 'charm-light']) {
    const surface = read(`src/themes/${theme}.css`).match(/--surface:#([0-9a-f]{6})/i)[1];
    const syntaxRules = css.slice(css.indexOf('/* Rust-generated finite syntax colors'));
    const palette = syntaxRules.split(`:root[data-theme="${theme}"] {`)[1].split('}')[0];
    const colors = [...palette.matchAll(/--syntax-([\w-]+): #([0-9a-f]{6})/gi)];
    assert.equal(colors.length, 6);
    for (const [, token, hex] of colors) {
      const a = luminance(hex), b = luminance(surface);
      assert.ok((Math.max(a,b)+0.05)/(Math.min(a,b)+0.05) >= 4.5, `${theme}: ${token}`);
    }
  }
});
