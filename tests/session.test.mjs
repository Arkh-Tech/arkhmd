import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

const read = (name) => readFileSync(new URL(`../${name}`, import.meta.url), 'utf8');

test('native startup and subsequent openings share the Rust document session', () => {
  const native = read('src-tauri/src/drop_file.rs');
  const lib = read('src-tauri/src/lib.rs');
  assert.match(lib, /\.manage\(session::Session::default\(\)\)/);
  assert.match(native, /fn file_identity[\s\S]*inspect_file\(path\)\?[\s\S]*path\.canonicalize\(\)/);
  assert.match(native, /fn render_startup[\s\S]*open_in_session\(webview, paths\)/);
  assert.match(native, /fn handle_request[\s\S]*match open_in_session\(&webview, &paths\)/);
  assert.match(native, /documents\.select\(&key\)[\s\S]*documents\.check_room\(\)\?[\s\S]*render_native\(webview, paths\)\?[\s\S]*documents\s*\.\s*insert\(\s*key\.clone\(\)\s*,\s*document\s*,\s*Some\(stamp\)\s*,?\s*\)/);
});

test('session storage does not extend filesystem IPC or reader permissions', () => {
  const session = read('src-tauri/src/session.rs');
  assert.match(session, /struct Entry\s*\{\s*id: u32,\s*path: PathBuf,\s*document: OpenedDocument,/);
  assert.match(session, /const MAX_SESSION_BYTES: usize = 64 \* 1024 \* 1024;/);
  assert.match(session, /const MAX_OPEN_DOCUMENTS: usize = 64;/);
  assert.doesNotMatch(session, /tauri::command|std::fs|\.eval\(/);
  assert.deepEqual(JSON.parse(read('src-tauri/capabilities/main.json')).permissions,
    ['allow-render-example', 'allow-open-document-dialog', 'allow-open-external-link', 'allow-search-document', 'allow-list-documents', 'allow-select-document', 'allow-close-document', 'allow-get-settings', 'allow-save-settings', 'allow-get-graphics', 'allow-save-graphics', 'allow-get-recent', 'allow-open-recent', 'allow-remove-recent', 'allow-clear-recent', 'allow-set-recent-enabled', 'allow-check-document-change', 'allow-reload-document', 'allow-get-auto-reload', 'allow-set-auto-reload', 'allow-auto-reload-document', 'allow-get-session-restore', 'allow-set-session-restore', 'allow-checkpoint-session']);
  const main = read('src/main.ts');
  assert.match(main, /disposeLinks\?\.\(\);\s*frame\?\.remove\(\)/);
  assert.match(main, /zoom\.attach\(child\);\s*search\.attach\(child\.contentDocument!, saved\?\.search\)/);
});

test('session mutations do not construct discarded HTML snapshots', () => {
  const session = read('src-tauri/src/session.rs');
  const select = session.slice(session.indexOf('fn select('), session.indexOf('fn snapshot('));
  const insert = session.slice(session.indexOf('fn insert('), session.indexOf('#[cfg(test)]'));
  assert.match(select, /->\s*bool/);
  assert.match(insert, /->\s*Result<\s*\(\)\s*,\s*String\s*>/);
  for (const body of [select, insert]) {
    assert.doesNotMatch(body, /\.clone\s*\(|\.snapshot\s*\(/);
  }
  const native = read('src-tauri/src/drop_file.rs');
  const restore = native.slice(native.indexOf('fn restore_saved_session('), native.indexOf('fn render_startup('));
  assert.doesNotMatch(restore, /\.snapshot\s*\(/);
});
