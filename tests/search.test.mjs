import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createSearch, readHits } from '../dist/components/search.js';

const read = name => readFileSync(new URL(`../${name}`, import.meta.url), 'utf8');

test('search response preserves ordered UTF-16 offsets and truncation', () => {
  assert.deepEqual(readHits([[[0, 0, 2], [0, 3, 4], [1, 0, 1]], true], ['😀 a', 'x']),
    [[[0, 0, 2], [0, 3, 4], [1, 0, 1]], true]);
  assert.deepEqual(readHits([[], false], []), [[], false]);
});

test('reject malformed, out-of-bounds and overlapping search ranges', () => {
  for (const hits of [null, [[], 1], [[[1, 0, 1]], false], [[[0, 0, 4]], false],
    [[[0, 1, 1]], false], [[[0, 0.5, 1]], false], [[[0, 1, 3], [0, 2, 3]], false],
    [[[0, 2, 3], [0, 0, 1]], false], [Array(1001).fill([0, 0, 1]), true]]) {
    assert.throws(() => readHits(hits, ['abc']));
  }
});

test('search uses a specific Rust IPC and native window accelerator', () => {
  assert.match(read('src-tauri/src/native_open.rs'), /CmdOrCtrl\+F/);
  assert.match(read('src-tauri/src/lib.rs'), /search::search_document/);
  assert.match(read('src-tauri/build.rs'), /"search_document"/);
  assert.match(read('src-tauri/src/search.rs'), /spawn_blocking/);
  assert.match(read('src/components/search.ts'), /invoke\('search_document', \{ blocks, query \}\)/);
  assert.match(read('src/main.ts'), /search.attach\(child.contentDocument!, saved\?\.search\)/);
  assert.match(read('src/viewer.html'), /script-src 'none'/);
  assert.doesNotMatch(read('src/components/search.ts'), /innerHTML|\.eval\(/);
});

test('search button and native Find event toggle the same panel and cancel pending work', () => {
  class Control extends EventTarget {
    hidden = false;
    disabled = false;
    value = '';
    attributes = new Map();
    focused = false;
    selected = false;
    setAttribute(key, value) { this.attributes.set(key, value); }
    focus() { this.focused = true; }
    select() { this.selected = true; }
  }
  const controls = Object.fromEntries(['search-panel', 'open-search', 'search-query', 'search-count',
    'search-prev', 'search-next', 'close-search'].map(id => [`#${id}`, new Control()]));
  const panel = controls['#search-panel'];
  const button = controls['#open-search'];
  const input = controls['#search-query'];
  panel.hidden = true;
  input.value = 'Markdown';
  const windowMock = new EventTarget();
  const timers = new Map();
  let timerId = 0;
  windowMock.setTimeout = callback => { timers.set(++timerId, callback); return timerId; };
  windowMock.clearTimeout = id => timers.delete(id);
  const previousDocument = globalThis.document;
  const previousWindow = globalThis.window;
  globalThis.document = { querySelector: selector => controls[selector] };
  globalThis.window = windowMock;
  let allowed = true;
  const click = () => button.dispatchEvent(new Event('click'));
  const shortcut = () => windowMock.dispatchEvent(new Event('arkhmd-find'));
  try {
    const search = createSearch(() => allowed, () => {});
    shortcut();
    assert.equal(panel.hidden, true, 'no reader yet');
    search.attach(new EventTarget(), { query: 'Markdown', open: false, current: -1 });
    click();
    assert.equal(panel.hidden, false);
    assert.equal(button.attributes.get('aria-expanded'), 'true');
    assert.equal(input.focused && input.selected, true);
    assert.equal(timers.size, 1);
    shortcut();
    assert.equal(panel.hidden, true);
    assert.equal(button.attributes.get('aria-expanded'), 'false');
    assert.equal(button.focused, true);
    assert.equal(timers.size, 0);
    assert.equal(input.value, 'Markdown');
    shortcut();
    assert.equal(panel.hidden, false);
    click();
    assert.equal(panel.hidden, true);
    click();
    click();
    assert.equal(panel.hidden, true);
    shortcut();
    shortcut();
    assert.equal(panel.hidden, true);
    allowed = false;
    shortcut();
    assert.equal(panel.hidden, true);
    allowed = true;
    click();
    allowed = false;
    shortcut();
    assert.equal(panel.hidden, false, 'do not interfere with modal or busy state');
    controls['#close-search'].dispatchEvent(new Event('click'));
    assert.equal(panel.hidden, true);
    assert.equal(timers.size, 0);
    // A closed search preserves its term only for its own document.
    const savedA = search.snapshot();
    assert.deepEqual(savedA, { query: 'Markdown', open: false, current: -1 });
    search.attach(new EventTarget());
    assert.deepEqual(search.snapshot(), { query: '', open: false, current: -1 });
    search.attach(new EventTarget(), { query: 'Rust', open: true, current: 3 });
    assert.deepEqual(search.snapshot(), { query: 'Rust', open: true, current: 3 });
    assert.equal(timers.size, 1);
    search.attach(new EventTarget(), savedA);
    assert.deepEqual(search.snapshot(), savedA);
    assert.equal(timers.size, 0, 'switch invalidates pending restored search');
  } finally {
    if (previousDocument === undefined) delete globalThis.document;
    else globalThis.document = previousDocument;
    if (previousWindow === undefined) delete globalThis.window;
    else globalThis.window = previousWindow;
  }
});
