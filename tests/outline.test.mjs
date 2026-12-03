import { test } from 'node:test';
import assert from 'node:assert/strict';
import { activeHeading, sectionCount } from '../dist/components/outline.js';
const heading = (top, visible = true) => ({ top, visible });
test('selects the nearest preceding visible heading, with a first-section fallback', () => {
  assert.equal(activeHeading([heading(100), heading(200)], false), 0);
  assert.equal(activeHeading([heading(-100), heading(48), heading(49)], false), 1);
  assert.equal(activeHeading([heading(-100), heading(-10, false), heading(80)], false), 0);
});
test('at the end, selects the final visible section', () => {
  assert.equal(activeHeading([heading(-100), heading(100), heading(0, false)], true), 1);
});
test('empty and entirely hidden outlines have no active entry', () => {
  assert.equal(activeHeading([], false), -1);
  assert.equal(activeHeading([heading(0, false)], true), -1);
});
test('section count handles empty, singular and plural states', () => {
  assert.equal(sectionCount(0), 'Nenhum título neste documento');
  assert.equal(sectionCount(1), '1 seção no documento');
  assert.equal(sectionCount(4), '4 seções no documento');
});
