import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

const read = (name) => readFileSync(new URL(`../${name}`, import.meta.url), 'utf8');

test('native selection delivers a rendered document, not a path or raw markdown', () => {
  const native = read('src-tauri/src/drop_file.rs');
  const main = read('src/main.ts');
  assert.match(native, /render_selected_with_resources\(&name, &text, images, remote\)/);
  assert.match(native, /parent\(\)[\s\S]*canonicalize\(\)/);
  assert.match(native, /blocking_show\(\)/);
  assert.match(native, /Ok\(_\) => "\{changed:true\}"/);
  assert.match(main, /applySession\(await requestSession\('list_documents'\)\)/);
  assert.match(main, /displayDocument\(snapshot.rendered, snapshot.name, snapshot.active === null, saved\)/);
  assert.doesNotMatch(main, /new File\(|readMarkdown\(|renderDocument\(/);
});

test('reader permits only data images, keeps scripts and network blocked', () => {
  const viewer = read('src/viewer.html');
  assert.match(viewer, /img-src data:;/);
  assert.match(viewer, /script-src 'none'/);
  assert.match(viewer, /connect-src 'none'/);
  assert.match(viewer, /frame-src 'none'/);
  const sanitizer = read('src-tauri/src/renderer/security.rs');
  assert.match(sanitizer, /\.url_schemes\(\["http", "https"\]/);
  assert.match(sanitizer, /"src" if tag == "img" => images/);
  assert.doesNotMatch(sanitizer, /"srcset"|"onerror"/);
  assert.equal(JSON.parse(read('src-tauri/tauri.conf.json')).app.security.csp.includes("img-src 'self' data:"), true);
});
