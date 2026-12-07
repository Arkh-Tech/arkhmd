import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createReadingViews, captureReading, restoreDetails, restorePosition } from '../dist/components/reading-state.js';

function reader(top, height = 1100, width = 700, zoom = '100', states = [true, false]) {
  const details = states.map(open => ({ open }));
  return { scrollingElement: { scrollTop: top, scrollHeight: height, clientHeight: 100, clientWidth: width },
    documentElement: { getAttribute: () => zoom }, querySelectorAll: () => details, details };
}
const searchA = { query: 'Rust', open: true, current: 2 };
const searchB = { query: 'Markdown', open: false, current: -1 };

test('document views are independent; closing prunes saved presentation and welcome is not stored', () => {
  const views = createReadingViews();
  views.remember(1, reader(350), searchA);
  views.remember(2, reader(720), searchB);
  views.remember(null, reader(90), searchA);
  assert.equal(views.get(null), undefined);
  assert.equal(views.get(1).top, 350);
  assert.deepEqual(views.get(1).search, searchA);
  assert.equal(views.get(2).top, 720);
  assert.deepEqual(views.get(2).search, searchB);
  views.retain([2]);
  assert.equal(views.get(1), undefined);
  assert.equal(views.get(3), undefined, 'reopened file with new Rust ID does not inherit closed state');
  assert.deepEqual(views.get(2).search, searchB);
  views.retain([]);
  assert.equal(views.get(2), undefined);
});

test('restore details and exact offset in the same width and zoom, clamp after layout change', () => {
  const saved = captureReading(reader(650), searchA);
  const target = reader(0, 1100, 700, '100', [false, true]);
  restoreDetails(target, saved);
  restorePosition(target, saved);
  assert.deepEqual(target.details.map(x => x.open), [true, false]);
  assert.equal(target.scrollingElement.scrollTop, 650);
  target.scrollingElement.scrollHeight = 300;
  restorePosition(target, saved);
  assert.equal(target.scrollingElement.scrollTop, 200);
});

test('changed width or zoom restores proportional progress and handles unscrollable documents', () => {
  const saved = captureReading(reader(400), searchA);
  for (const target of [reader(0, 2100, 400), reader(0, 2100, 700, '150')]) {
    restorePosition(target, saved);
    assert.equal(target.scrollingElement.scrollTop, 800);
  }
  const short = captureReading(reader(0, 100), searchB);
  const target = reader(900, 1100, 400);
  restorePosition(target, short);
  assert.equal(target.scrollingElement.scrollTop, 0);
  assert.equal(captureReading({ scrollingElement: null }, searchA), undefined);
});

test('saved disclosure state has a finite bound', () => {
  const saved = captureReading(reader(0, 1100, 700, '100', Array(5000).fill(true)), searchA);
  assert.equal(saved.details.length, 4096);
  const target = reader(0, 1100, 700, '100', Array(5000).fill(false));
  restoreDetails(target, saved);
  assert.equal(target.details[4095].open, true);
  assert.equal(target.details[4096].open, false);
});
