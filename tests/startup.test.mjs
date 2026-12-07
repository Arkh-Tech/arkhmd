import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { readInitialDocument } from '../dist/components/document.js';

const read = (name) => readFileSync(new URL(`../${name}`, import.meta.url), 'utf8');

test('initial response distinguishes an opened file, welcome and fallback error', () => {
  const rendered = ['<p>ok</p>', []];
  for (const value of [[null, rendered, null], ['ação.md', rendered, null], [null, rendered, 'erro']]) {
    assert.deepEqual(readInitialDocument(value), value);
  }
  for (const value of [rendered, [42, rendered, null], [null, rendered, true], [null, ['html'], null]]) {
    assert.throws(() => readInitialDocument(value));
  }
});

test('startup uses native process arguments and the existing pathless command', () => {
  const native = read('src-tauri/src/startup.rs');
  const lib = read('src-tauri/src/lib.rs');
  assert.match(native, /std::env::args_os\(\)\.skip\(1\)/);
  assert.match(native, /spawn_blocking[\s\S]*drop_file::render_startup/);
  assert.match(lib, /async fn render_example\(app: tauri::AppHandle\)/);
  assert.match(read('src/main.ts'), /applySession\(await requestSession\('list_documents'\)\)/);
  assert.match(read('src/components/document.ts'), /invoke\('render_example'\)/);
  assert.deepEqual(JSON.parse(read('src-tauri/capabilities/main.json')).permissions,
    ['allow-render-example', 'allow-render-document', 'allow-open-document-dialog', 'allow-open-external-link', 'allow-search-document', 'allow-list-documents', 'allow-select-document', 'allow-close-document']);
});
