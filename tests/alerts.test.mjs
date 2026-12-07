import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
const read = path => readFileSync(new URL(`../${path}`, import.meta.url), 'utf8');
const renderer = read('src-tauri/src/renderer/mod.rs');
const alerts = read('src-tauri/src/renderer/alerts.rs');
const security = read('src-tauri/src/renderer/security.rs');
const css = read('src/viewer.css');
const kinds = ['note', 'tip', 'important', 'warning', 'caution'];

test('typed GFM alerts use existing parser and sanitizer, not a text replacement or reader script', () => {
  assert.match(renderer, /Options::ENABLE_GFM/);
  assert.match(renderer, /other => alerts::decorate\(other\)/);
  assert.match(renderer, /html::push_html[\s\S]*security::sanitize\(&output, images, remote\)/);
  assert.match(alerts, /Event::Start\(Tag::BlockQuote\(Some\(kind\)\)\)/);
  assert.match(alerts, /Event::End\(TagEnd::BlockQuote\(Some\(_\)\)\)/);
  for (const kind of kinds) {
    assert.ok(alerts.includes(`markdown-alert-${kind}`));
    assert.ok(read('src-tauri/examples/alerts-check.md').includes(`[!${kind.toUpperCase()}]`));
  }
  assert.match(security, /\.add_tag_attributes\("blockquote", &\["class"\]\)/);
  assert.match(security, /\.add_tag_attributes\("p", &\["class"\]\)/);
  assert.match(security, /"class" if super::alerts::allowed_class\(tag, value\)/);
  assert.match(read('src/viewer.html'), /script-src 'none'/);
  assert.doesNotMatch(css.slice(css.indexOf('/* GitHub-style alerts:')), /url\s*\(/i);
});

function luminance(hex) {
  return hex.match(/\w\w/g).map(x => parseInt(x, 16) / 255)
    .map(x => x <= 0.04045 ? x / 12.92 : ((x + 0.055) / 1.055) ** 2.4)
    .reduce((sum, value, i) => sum + value * [0.2126, 0.7152, 0.0722][i], 0);
}

test('all five alert title colors reach 4.5:1 against each theme surface', () => {
  const rules = css.slice(css.indexOf('/* GitHub-style alerts:'));
  for (const theme of ['arkh-dark', 'arkh-light', 'charm-dark', 'charm-light']) {
    const surface = read(`src/themes/${theme}.css`).match(/--surface:#([0-9a-f]{6})/i)[1];
    const selector = theme.endsWith('light') ? ':root[data-theme$="light"] {' : ':root {';
    const palette = rules.split(selector)[1].split('}')[0];
    for (const kind of kinds) {
      const hex = palette.match(new RegExp(`--alert-${kind}: #([0-9a-f]{6})`, 'i'))[1];
      const a = luminance(hex), b = luminance(surface);
      assert.ok((Math.max(a,b)+0.05)/(Math.min(a,b)+0.05) >= 4.5, `${theme}: ${kind}`);
    }
  }
});
