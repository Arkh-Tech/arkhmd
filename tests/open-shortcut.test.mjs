import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

const read = (name) => readFileSync(new URL(`../${name}`, import.meta.url), 'utf8');

test('native menu and toolbar use the same path-free dialog command', () => {
  const native = read('src-tauri/src/native_open.rs');
  const lib = read('src-tauri/src/lib.rs');
  const main = read('src/main.ts');
  assert.match(native, /CmdOrCtrl\+O/);
  assert.match(native, /fn open_document_dialog\(app: AppHandle\)/);
  assert.match(lib, /\.menu\(native_open::menu\)/);
  assert.match(lib, /native_open::open_dialog\(app\)/);
  assert.match(main, /openNativeDialog\(\)/);
  assert.doesNotMatch(main, /showFilePicker|isOpenShortcut/);
});

test('reader stays scriptless and plugin permissions are not granted to JavaScript', () => {
  const caps = JSON.parse(read('src-tauri/capabilities/main.json'));
  assert.deepEqual(caps.permissions, ['allow-render-example', 'allow-open-document-dialog', 'allow-open-external-link', 'allow-search-document', 'allow-list-documents', 'allow-select-document', 'allow-close-document', 'allow-get-settings', 'allow-save-settings', 'allow-get-graphics', 'allow-save-graphics', 'allow-get-recent', 'allow-open-recent', 'allow-remove-recent', 'allow-clear-recent', 'allow-set-recent-enabled', 'allow-check-document-change', 'allow-reload-document', 'allow-get-auto-reload', 'allow-set-auto-reload', 'allow-auto-reload-document', 'allow-get-session-restore', 'allow-set-session-restore', 'allow-checkpoint-session']);
  assert.match(read('src/main.ts'), /setAttribute\('sandbox', 'allow-same-origin'\)/);
  assert.match(read('src/viewer.html'), /script-src 'none'/);
  assert.doesNotMatch(read('src/viewer.html'), /type="file"/);
});
