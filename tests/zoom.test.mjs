import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createZoom, nextZoom } from '../dist/components/zoom.js';
const read = name => readFileSync(new URL(`../${name}`, import.meta.url), 'utf8');

test('text zoom steps are bounded and reset to 100%', () => {
  assert.equal(nextZoom(100, 'in'), 110);
  assert.equal(nextZoom(100, 'out'), 90);
  assert.equal(nextZoom(80, 'out'), 80);
  assert.equal(nextZoom(160, 'in'), 160);
  assert.equal(nextZoom(150, 'reset'), 100);
  for (let value = 80; value <= 160; value += 10) {
    assert.match(read('src/viewer.css'), new RegExp(`html\\[data-reader-zoom="${value}"\\]`));
  }
});

test('native zoom menu registers actions on both platform branches and dispatches fixed events', () => {
  const menu = read('src-tauri/src/native_open.rs');
  const lib = read('src-tauri/src/lib.rs');
  const zoom = read('src/components/zoom.ts');
  for (const key of ['Equal', 'Shift+Equal', 'NumpadAdd', 'Minus', 'NumpadSubtract', '0']) {
    assert.ok(menu.includes(`Some("CmdOrCtrl+${key}")`));
  }
  for (const action of ['in', 'out', 'reset']) {
    assert.ok(menu.includes(`window.dispatchEvent(new Event('arkhmd-zoom-${action}'));`));
    assert.ok(zoom.includes(`window.addEventListener('arkhmd-zoom-${action}', () => apply('${action}'))`));
  }
  assert.match(menu, /Menu::with_items\(app, &\[&application, &file, &edit, &view\]\)/);
  assert.match(menu, /Menu::with_items\(app, &\[&file, &edit, &view\]\)/);
  assert.match(lib, /native_open::zoom_event\(event.id\(\).as_ref\(\)\)/);
  assert.doesNotMatch(zoom, /addEventListener\('keydown'/);
});

test('zoom controls and shortcuts target only the attached reader, retaining scale on replacement', () => {
  class Control extends EventTarget {
    disabled = false;
    textContent = '';
    setAttribute() {}
  }
  const controls = Object.fromEntries(['zoom-out', 'zoom-reset', 'zoom-in', 'zoom-value'].map(id => [`#${id}`, new Control()]));
  class Reader extends EventTarget {
    documentElement = { dataset: {}, setAttribute(name, value) {
      assert.equal(name, 'data-reader-zoom');
      this.dataset.readerZoom = value;
    } };
    getElementById(id) { return id === 'markdown-content' ? {} : null; }
    scrollingElement = { scrollHeight: 1100, clientHeight: 100, scrollTop: 500 };
  }
  class Frame extends EventTarget {
    constructor(doc) { super(); this.contentDocument = doc; }
  }
  const parent = new EventTarget();
  parent.querySelector = selector => controls[selector];
  const oldDocument = globalThis.document;
  const oldWindow = globalThis.window;
  const nativeWindow = new EventTarget();
  globalThis.window = nativeWindow;
  globalThis.document = parent;
  let allowed = true, refreshed = 0;
  const click = id => controls[`#${id}`].dispatchEvent(new Event('click'));
  const native = action => nativeWindow.dispatchEvent(new Event(`arkhmd-zoom-${action}`));
  const key = target => {
    const event = new Event('keydown', { cancelable: true });
    Object.assign(event, { key: '+', ctrlKey: true, metaKey: false, altKey: false, isComposing: false });
    target.dispatchEvent(event);
  };
  try {
    const zoom = createZoom(() => allowed, () => refreshed++);
    assert.equal(controls['#zoom-in'].disabled, true);
    native('in');
    assert.equal(controls['#zoom-value'].textContent, '100%');
    const first = new Reader();
    const frame = new Frame(first);
    zoom.attach(frame);
    assert.equal(first.documentElement.dataset.readerZoom, '100');
    for (const invalid of [NaN, Infinity, 79, 85, 160.1, 170, '120']) assert.equal(zoom.setValue(invalid), false);
    assert.equal(zoom.getValue(), 100);
    // Trusted settings can change the scale while ordinary shortcuts are guarded.
    allowed = false;
    assert.equal(zoom.setValue(150), true);
    assert.equal(first.documentElement.dataset.readerZoom, '150');
    native('out');
    assert.equal(zoom.getValue(), 150);
    assert.equal(zoom.setValue(100), true);
    allowed = true;
    click('zoom-in');
    assert.equal(first.documentElement.dataset.readerZoom, '110');
    assert.equal(first.scrollingElement.scrollTop, 500);
    native('out');
    assert.equal(first.documentElement.dataset.readerZoom, '100');
    for (let i = 0; i < 10; i++) click('zoom-out');
    assert.equal(controls['#zoom-value'].textContent, '80%');
    assert.equal(controls['#zoom-out'].disabled, true);
    const second = new Reader();
    const nextFrame = new Frame(second);
    zoom.attach(nextFrame);
    assert.equal(second.documentElement.dataset.readerZoom, '80');
    key(first);
    key(parent);
    assert.equal(second.documentElement.dataset.readerZoom, '80');
    native('in');
    assert.equal(second.documentElement.dataset.readerZoom, '90');
    allowed = false;
    click('zoom-in');
    native('in');
    assert.equal(second.documentElement.dataset.readerZoom, '90');
    allowed = true;
    native('reset');
    assert.equal(second.documentElement.dataset.readerZoom, '100');
    // Repeated commands, then a new inner document without a new iframe.
    for (let i = 0; i < 4; i++) {
      click('zoom-in');
      assert.equal(second.documentElement.dataset.readerZoom, String(110 + i * 10));
      click('zoom-out');
      assert.equal(second.documentElement.dataset.readerZoom, String(100 + i * 10));
      click('zoom-in');
    }
    const third = new Reader();
    nextFrame.contentDocument = third;
    nextFrame.dispatchEvent(new Event('load'));
    assert.equal(third.documentElement.dataset.readerZoom, '140');
    key(second);
    key(third);
    assert.equal(third.documentElement.dataset.readerZoom, '140');
    native('out');
    assert.equal(third.documentElement.dataset.readerZoom, '130');
    const fourth = new Reader();
    nextFrame.contentDocument = fourth;
    click('zoom-in'); // Also detect replacement before a load event is delivered.
    assert.equal(fourth.documentElement.dataset.readerZoom, '140');
    assert.equal(third.documentElement.dataset.readerZoom, '130');
    nextFrame.contentDocument = null;
    nextFrame.dispatchEvent(new Event('load'));
    assert.equal(controls['#zoom-in'].disabled, true);
    nextFrame.contentDocument = fourth;
    nextFrame.dispatchEvent(new Event('load'));
    click('zoom-reset');
    assert.equal(fourth.documentElement.dataset.readerZoom, '100');
    for (let cycle = 0; cycle < 3; cycle++) {
      for (let value = 110; value <= 160; value += 10) {
        native('in');
        assert.equal(fourth.documentElement.dataset.readerZoom, String(value));
      }
      native('in');
      assert.equal(fourth.documentElement.dataset.readerZoom, '160');
      for (let value = 150; value >= 80; value -= 10) {
        native('out');
        assert.equal(fourth.documentElement.dataset.readerZoom, String(value));
      }
      native('out');
      assert.equal(fourth.documentElement.dataset.readerZoom, '80');
      native('reset');
      assert.equal(fourth.documentElement.dataset.readerZoom, '100');
    }
    assert.ok(refreshed >= 6);
  } finally {
    if (oldDocument === undefined) delete globalThis.document;
    else globalThis.document = oldDocument;
    if (oldWindow === undefined) delete globalThis.window;
    else globalThis.window = oldWindow;
  }
});

test('zoom uses trusted CSS root and preserves reader CSP and search attachment', () => {
  assert.match(read('src/main.ts'), /zoom.attach\(child\);\s*search.attach\(child.contentDocument!, saved\?\.search\)/);
  assert.doesNotMatch(read('src/viewer.css'), /--reader-scale/);
  for (let value = 80; value <= 160; value += 10) {
    assert.ok(read('src/viewer.css').includes(`html[data-reader-zoom="${value}"] { font-size: ${16 * value / 100}px; }`));
  }
  assert.match(read('src/viewer.html'), /script-src 'none'/);
  assert.doesNotMatch(read('src/components/zoom.ts'), /innerHTML|\.style\.|invoke\(|localStorage/);
});
