import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { copyPlainText } from '../dist/components/code-copy.js';

function host({ success = true, modern = true, reject = false, throws = false } = {}) {
  const field = { removed: false, focus() {}, select() { this.selected = true; }, remove() { this.removed = true; } };
  const calls = [];
  const doc = {
    createElement(tag) { assert.equal(tag, 'textarea'); return field; },
    body: { append(node) { assert.equal(node, field); } },
    execCommand(command) {
      assert.equal(command, 'copy'); assert.equal(field.selected, true);
      calls.push(['legacy', field.value]);
      if (throws) throw Error('blocked');
      return success;
    },
    defaultView: { navigator: { clipboard: modern ? { async writeText(text) {
      calls.push(['modern', text]); if (reject) throw Error('denied');
    } } : undefined } },
  };
  return { doc, field, calls };
}
const sample = '  let café = "<tag>& 🐈";\n\tprintln!("ok");\n\n';

test('copy preserves indentation, Unicode and trailing newline; removes temporary field', async () => {
  const { doc, field, calls } = host();
  let focus = 0;
  assert.equal(await copyPlainText(doc, sample, () => focus++), true);
  assert.deepEqual(calls, [['legacy', sample]]);
  assert.equal(field.removed, true);
  assert.equal(focus, 1);
});

test('clipboard fallback reports actual rejection and does not leave a field', async () => {
  for (const options of [{ success: false }, { throws: true }, { success: false, reject: true }, { success: false, modern: false }]) {
    const { doc, field, calls } = host(options);
    assert.equal(await copyPlainText(doc, sample, () => {}), !options.reject && options.modern !== false);
    assert.equal(field.removed, true);
    assert.deepEqual(calls, options.modern === false ? [['legacy', sample]] : [['legacy', sample], ['modern', sample]]);
  }
});

test('empty or oversized text does not touch clipboard', async () => {
  const { doc, calls } = host();
  assert.equal(await copyPlainText(doc, '', () => {}), false);
  assert.equal(await copyPlainText(doc, 'x'.repeat(4 * 1024 * 1024 + 1), () => {}), false);
  assert.deepEqual(calls, []);
});

test('copy controls are trusted, isolated from search, and disposed on document switch', () => {
  const read = path => readFileSync(new URL(`../${path}`, import.meta.url), 'utf8');
  const code = read('src/components/code-copy.ts');
  const main = read('src/main.ts');
  assert.match(code, /!event\.isTrusted \|\| !current\(\)/);
  assert.match(code, /const text = code\.textContent/);
  assert.match(code, /const button = host\.createElement\('button'\)/);
  assert.doesNotMatch(code, /reader\.createElement\('button'\)/);
  assert.match(code, /reader\.elementFromPoint\(x, y\) !== slot/);
  assert.match(code, /view\.cancelAnimationFrame\(animation\)/);
  assert.match(code, /layer\.remove\(\)/);
  assert.match(code, /button\.removeEventListener\('click', click\)/);
  assert.match(main, /disposeCodeCopy\?\.\(\);[\s\S]*?frame\?\.remove\(\)/);
  assert.match(main, /installCodeCopy\(child, document,\s*\(\) => frame === child && !busy && aboutModal\.hidden\)/);
  assert.match(read('src/components/search.ts'), /section\.external-links, \.arkhmd-code-actions/);
  assert.match(read('src/viewer.html'), /script-src 'none'/);
  assert.match(main, /setAttribute\('sandbox', 'allow-same-origin'\)/);
});

test('parent overlay keeps copy controls out of the scriptless reader and rejects stale clicks', async () => {
  const { installCodeCopy } = await import('../dist/components/code-copy.js');
  const make = tag => ({
    tag, children: [], className: '', textContent: '', isConnected: true, style: {}, listeners: new Map(),
    setAttribute() {}, classList: { contains: () => false },
    append(...nodes) { this.children.push(...nodes); }, before(wrapper) { this.wrapper = wrapper; },
    addEventListener(type, listener) { this.listeners.set(type, listener); },
    removeEventListener(type) { this.listeners.delete(type); },
    remove() { this.isConnected = false; }, focus() {},
    getBoundingClientRect() { return { left: 0, top: 0, width: 300, height: 300 }; },
  });
  const pre = make('pre');
  const code = make('code');
  code.parentElement = pre;
  code.getAttribute = () => 'language-Rust';
  code.textContent = sample;
  const surface = make('surface');
  const { doc, calls } = host();
  const originalCreate = doc.createElement;
  let nextFrame;
  let cancelled = false;
  let active = true;
  let clipped = false;
  let top = 25;
  const view = {
    ...doc.defaultView,
    requestAnimationFrame(callback) { nextFrame = callback; return 1; },
    cancelAnimationFrame() { cancelled = true; },
    setTimeout() { return 2; }, clearTimeout() {},
  };
  doc.defaultView = view;
  doc.createElement = tag => tag === 'textarea' ? originalCreate(tag) : make(tag);
  const reader = {
    getElementById: () => ({ querySelectorAll: () => [code] }),
    createElement: make,
    documentElement: { clientWidth: 300, clientHeight: 300 },
    scrollingElement: { scrollTop: 0, scrollLeft: 0, scrollHeight: 500, scrollWidth: 300 },
    elementFromPoint: () => clipped ? null : slot,
  };
  const frame = { contentDocument: reader, parentElement: surface, isConnected: true,
    clientLeft: 0, clientTop: 0, getBoundingClientRect: () => ({ left: 20, top: 10, width: 300, height: 300 }) };
  const dispose = installCodeCopy(frame, doc, () => active);
  const slot = pre.wrapper.children[0].children[1];
  slot.getBoundingClientRect = () => ({ left: 120, right: 208, top, bottom: top + 28, width: 88, height: 28 });
  const layer = surface.children[0];
  const button = layer.children[1];
  const click = (trusted = true) => button.listeners.get('click')({ isTrusted: trusted, detail: 1, clientX: 150, clientY: 45 });
  nextFrame(0);
  assert.equal(button.hidden, false);
  assert.equal(button.style.left, '140px');
  assert.equal(button.style.top, '35px');
  assert.equal(slot.listeners.size, 0);
  click(false);
  top = 90;
  click(); // The old button location is no longer over its slot.
  assert.deepEqual(calls, []);
  top = 25;
  click();
  await new Promise(resolve => setImmediate(resolve));
  assert.deepEqual(calls, [['legacy', sample]]);
  assert.equal(button.textContent, 'Copiado');
  clipped = true;
  nextFrame(200);
  assert.equal(button.hidden, true);
  click();
  assert.equal(calls.length, 1);
  active = false;
  nextFrame(400);
  assert.equal(layer.hidden, true);
  dispose();
  assert.equal(cancelled, true);
  assert.equal(layer.isConnected, false);
  assert.equal(button.listeners.size, 0);
});
