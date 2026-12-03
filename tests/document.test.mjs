import { test } from 'node:test';
import assert from 'node:assert/strict';
import { presentationClasses, headingLabel, readRenderedDocument } from '../dist/components/document.js';

test('only finite presentation tokens; last safe declaration wins', () => {
  assert.deepEqual(presentationClasses('color:green;text-align:center;color:red'), ['md-color-red', 'md-text-align-center']);
  assert.deepEqual(presentationClasses('background:url(x);color:var(--x);color:green!important;constructor:x;position:fixed'), []);
  assert.deepEqual(presentationClasses('text-align:right;font-weight:700'), ['md-text-align-right', 'md-font-weight-700']);
});

test('heading labels preserve Unicode and normalize whitespace', () => {
  assert.equal(headingLabel('  Código\n de  exemplo  '), 'Código de exemplo');
  assert.equal(headingLabel('  '), '');
});

test('rendered response keeps Rust HTML and catalog together', () => {
  assert.deepEqual(readRenderedDocument(['<p>ok</p>', ['https://example.org/']]), ['<p>ok</p>', ['https://example.org/']]);
  for (const value of ['html', ['html'], ['html', [42]], [42, []]]) {
    assert.throws(() => readRenderedDocument(value));
  }
});
