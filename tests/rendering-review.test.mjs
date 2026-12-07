import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
const read = path => readFileSync(new URL(`../${path}`, import.meta.url), 'utf8');
const css = read('src/viewer.css');

function luminance(hex) {
  const full = hex.length === 3 ? [...hex].map(c => c + c).join('') : hex;
  return full.match(/../g).map(c => parseInt(c, 16) / 255)
    .map(v => v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4)
    .reduce((sum, v, i) => sum + v * [0.2126, 0.7152, 0.0722][i], 0);
}
function contrast(fg, bg) {
  const a = luminance(fg), b = luminance(bg);
  return (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
}

test('reader text accents and allowed HTML colors reach 4.5:1 on all three theme surfaces', () => {
  for (const theme of ['arkh-dark', 'arkh-light', 'charm-dark', 'charm-light']) {
    const palette = Object.fromEntries([...read(`src/themes/${theme}.css`).matchAll(/--([\w-]+):#([\da-f]+)/gi)].map(([, k, v]) => [k, v]));
    const accent = theme === 'arkh-light'
      ? css.match(/:root\[data-theme="arkh-light"\] \{ --reader-accent-text: #([\da-f]{6}); \}/i)[1]
      : palette.accent;
    const colors = ['green', 'red', 'blue'].map(name => {
      const selector = theme.endsWith('dark') ? '\\[data-theme\\$="dark"\\] ' : '(?:^|\\n)';
      return css.match(new RegExp(`${selector}\\.md-color-${name} \\{ color: #([\\da-f]{6}); \\}`, 'i'))[1];
    });
    const copyColor = theme === 'arkh-light'
      ? read('src/styles.css').match(/\[data-theme="arkh-light"\] \.code-copy-layer \.arkhmd-code-copy \{ color: #([\da-f]{6}); \}/i)[1]
      : palette.accent;
    for (const bg of ['raised', 'hover']) {
      assert.ok(contrast(copyColor, palette[bg]) >= 4.5, `${theme}: copy button on ${bg}`);
    }
    for (const bg of ['bg', 'surface', 'raised']) {
      for (const fg of [accent, palette.muted, ...colors]) {
        assert.ok(contrast(fg, palette[bg]) >= 4.5, `${theme}: #${fg} on ${bg}`);
      }
    }
  }
  assert.match(css, /summary\s*\{[^}]*color: var\(--reader-accent-text\)/);
  for (const prefix of ['anchor', 'external']) {
    assert.match(css, new RegExp(`a\\[href\\^="#arkhmd-${prefix}-"\\] \\{ color: var\\(--reader-accent-text\\)`));
  }
});

test('advanced presentation retains the exact reader CSP and narrow application capabilities', () => {
  const policy = read('src/viewer.html').match(/http-equiv="Content-Security-Policy" content="([^"]+)"/)[1];
  assert.deepEqual(Object.fromEntries(policy.split(';').map(s => s.trim().split(/\s+/)).map(([k, ...v]) => [k, v])), {
    'default-src': ["'none'"], 'style-src': ["'self'"], 'script-src': ["'none'"], 'img-src': ['data:'],
    'connect-src': ["'none'"], 'frame-src': ["'none'"], 'object-src': ["'none'"],
    'base-uri': ["'none'"], 'form-action': ["'none'"],
  });
  assert.doesNotMatch(read('src/viewer.html'), /<script\b/i);
  const main = read('src/main.ts');
  assert.match(main, /setAttribute\('sandbox', 'allow-same-origin'\)/);
  assert.doesNotMatch(main, /allow-scripts/);
  const config = JSON.parse(read('src-tauri/tauri.conf.json'));
  assert.equal(config.app.withGlobalTauri, false);
  assert.equal(config.app.windows.find(w => w.label === 'main').devtools, false);
  assert.equal(config.bundle.active, false);
  assert.deepEqual(config.app.security.capabilities, ['main']);
  const capability = JSON.parse(read('src-tauri/capabilities/main.json'));
  assert.deepEqual(capability.windows, ['main']);
  assert.deepEqual([...capability.permissions].sort(), ['allow-render-example',
    'allow-open-document-dialog', 'allow-open-external-link', 'allow-search-document',
    'allow-list-documents', 'allow-select-document', 'allow-close-document', 'allow-get-settings', 'allow-save-settings', 'allow-get-graphics', 'allow-save-graphics', 'allow-get-recent', 'allow-open-recent', 'allow-remove-recent', 'allow-clear-recent', 'allow-set-recent-enabled', 'allow-check-document-change', 'allow-reload-document', 'allow-get-auto-reload', 'allow-set-auto-reload', 'allow-auto-reload-document', 'allow-get-session-restore', 'allow-set-session-restore', 'allow-checkpoint-session'].sort());
});

test('combined review fixture exercises the previously separate rendering features', () => {
  const fixture = read('src-tauri/examples/rendering-review.md');
  for (const marker of ['[!NOTE]', '[!TIP]', '[!IMPORTANT]', '[!WARNING]', '[!CAUTION]', '```rust',
    '```unknown-arkhmd-language', '<details>', '<table>', 'color:green', '[x]', '[ ]', '#navegação',
    'café 🐈', 'arkhmd-code-copy', 'javascript:', '<script>']) {
    assert.ok(fixture.includes(marker), `missing ${marker}`);
  }
});
