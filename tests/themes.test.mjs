import { test } from 'node:test';
import assert from 'node:assert/strict';
import { applyTheme, isTheme, themes } from '../dist/components/themes.js';
test('all four approved themes can be applied', () => {
  const root = { dataset: {} };
  for (const theme of themes) {
    assert.equal(isTheme(theme), true);
    assert.equal(applyTheme(root, theme), true);
    assert.equal(root.dataset.theme, theme);
  }
});
test('unknown themes do not change the current theme', () => {
  const root = { dataset: { theme: 'arkh-dark' } };
  assert.equal(applyTheme(root, 'invalid'), false);
  assert.equal(root.dataset.theme, 'arkh-dark');
});
