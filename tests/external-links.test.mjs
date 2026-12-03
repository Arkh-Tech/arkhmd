import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
const read = (file) => readFileSync(new URL(`../${file}`, import.meta.url), 'utf8');

test('official opener is Rust-only and requires native confirmation', () => {
  const native = read('src-tauri/src/native_links.rs');
  assert.match(read('src-tauri/Cargo.toml'), /tauri-plugin-opener = "=2\.7\.3"/);
  assert.match(read('src-tauri/src/lib.rs'), /\.open_js_links_on_click\(false\)/);
  assert.match(native, /validated_url\(&url\)/);
  assert.match(native, /blocking_show\(\)/);
  assert.match(native, /if !accepted \{\s*return Ok\(false\);/);
  assert.match(native, /\.open_url\(url, None::<&str>\)/);
  assert.doesNotMatch(native, /open_path|Command::new/);
  const caps = JSON.parse(read('src-tauri/capabilities/main.json'));
  assert.ok(!caps.permissions.some(p => p.startsWith('opener:')));
  assert.ok(!Object.keys(JSON.parse(read('package.json')).dependencies).some(p => p.includes('opener')));
});

test('link action lives outside the scriptless reader', () => {
  assert.doesNotMatch(read('src/index.html'), /id="external-links-bar"/);
  assert.match(read('src/main.ts'), /watchExternalLinks\(child, urls,/);
  assert.match(read('src/main.ts'), /openExternalLink\(url\)/);
  assert.match(read('src/components/document.ts'), /invoke\('open_external_link', \{ url \}\)/);
  assert.match(read('src/main.ts'), /disposeLinks\?\.\(\)/);
  assert.match(read('src/main.ts'), /sandbox', 'allow-same-origin'/);
  assert.match(read('src/viewer.html'), /script-src 'none'/);
});

test('fragment routing uses only the current Rust catalog', async () => {
  const { externalDestination } = await import('../dist/components/external-links.js');
  const urls = ['https://example.com/', 'http://example.org/'];
  assert.equal(externalDestination('#arkhmd-external-1', urls), urls[0]);
  assert.equal(externalDestination('#arkhmd-external-2', urls), urls[1]);
  for (const hash of ['#arkhmd-anchor-1', '#arkhmd-external-0', '#arkhmd-external-01', '#arkhmd-external-3', '#arkhmd-external-129', '#arkhmd-external-1x', 'https://example.com/']) {
    assert.equal(externalDestination(hash, urls), undefined);
  }
});

test('trusted parent rearms repeated links and disposes the observer', async () => {
  const { watchExternalLinks } = await import('../dist/components/external-links.js');
  let tick, cleared = false;
  const original = globalThis.window;
  globalThis.window = { setInterval: (fn) => { tick = fn; return 1; }, clearInterval: () => { cleared = true; } };
  const catalog = { hidden: false, querySelectorAll: () => [{}, {}] };
  const doc = { querySelector: () => catalog };
  const location = { hash: '', href: 'tauri://localhost/viewer.html' };
  const reader = { location, history: { replaceState: (_state, _title, url) => {
    location.href = url; location.hash = url.includes('#') ? '#' + url.split('#')[1] : '';
  } } };
  const frame = { contentDocument: doc, contentWindow: reader, isConnected: true };
  const calls = [];
  const change = hash => { location.hash = hash; location.href = 'tauri://localhost/viewer.html' + hash; tick(); };
  try {
    const dispose = watchExternalLinks(frame, ['https://example.org/'], url => calls.push(url), () => assert.fail('unexpected fallback'));
    assert.equal(catalog.hidden, true);
    change('#arkhmd-anchor-example');
    change('#arkhmd-external-1');
    assert.equal(location.hash, '#arkhmd-anchor-example');
    tick();
    change('#arkhmd-external-1');
    assert.deepEqual(calls, ['https://example.org/', 'https://example.org/']);
    change('#arkhmd-external-999');
    frame.contentDocument = {};
    change('#arkhmd-external-1');
    assert.equal(calls.length, 2);
    dispose(); assert.equal(cleared, true);
  } finally { globalThis.window = original; }
});
