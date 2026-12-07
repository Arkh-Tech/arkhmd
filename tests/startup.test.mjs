import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { readInitialDocument } from '../dist/components/document.js';

const read = (name) => readFileSync(new URL(`../${name}`, import.meta.url), 'utf8');

test('initial response contains only a nullable warning, not a discarded HTML snapshot', () => {
  for (const value of [null, 'erro', '1 documento não restaurado']) {
    assert.equal(readInitialDocument(value), value);
  }
  for (const value of [undefined, 42, true, {}, ['<p>ok</p>', []], [null, ['html', []], null]]) {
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
    ['allow-render-example', 'allow-open-document-dialog', 'allow-open-external-link', 'allow-search-document', 'allow-list-documents', 'allow-select-document', 'allow-close-document', 'allow-get-settings', 'allow-save-settings', 'allow-get-graphics', 'allow-save-graphics', 'allow-get-recent', 'allow-open-recent', 'allow-remove-recent', 'allow-clear-recent', 'allow-set-recent-enabled', 'allow-check-document-change', 'allow-reload-document', 'allow-get-auto-reload', 'allow-set-auto-reload', 'allow-auto-reload-document', 'allow-get-session-restore', 'allow-set-session-restore', 'allow-checkpoint-session']);
});

test('initial IPC is metadata-only; the existing list command delivers the reader payload', () => {
  const startup = read('src-tauri/src/startup.rs');
  const initial = startup.slice(startup.indexOf('fn initial_document('), startup.indexOf('#[cfg(test)]'));
  assert.match(initial, /->\s*Option<String>/);
  assert.doesNotMatch(initial, /renderer::render|\.snapshot\s*\(/);
  const lib = read('src-tauri/src/lib.rs');
  assert.match(lib, /finish_startup\(warning\.is_some\(\)\)/);
  assert.match(lib, /startup::finish_initial\(&app\);\s*warning/);
  const main = read('src/main.ts');
  assert.match(main, /const startupError = await renderInitialDocument\(\);[\s\S]*?sessionRestore\.initialize\(\)[\s\S]*?applySession\(await requestSession\('list_documents'\)\)/);
});
