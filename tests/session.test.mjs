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
  assert.match(native, /documents\.select\(&key\)[\s\S]*documents\.check_room\(\)\?[\s\S]*render_native\(webview, paths\)\?[\s\S]*documents\.insert\(key, document\)/);
});

test('session storage does not extend filesystem IPC or reader permissions', () => {
  const session = read('src-tauri/src/session.rs');
  assert.match(session, /struct Entry\s*\{\s*id: u32,\s*path: PathBuf,\s*document: OpenedDocument,/);
  assert.match(session, /const MAX_SESSION_BYTES: usize = 64 \* 1024 \* 1024;/);
  assert.match(session, /const MAX_OPEN_DOCUMENTS: usize = 64;/);
  assert.doesNotMatch(session, /tauri::command|std::fs|\.eval\(/);
  assert.deepEqual(JSON.parse(read('src-tauri/capabilities/main.json')).permissions,
    ['allow-render-example', 'allow-render-document', 'allow-open-document-dialog', 'allow-open-external-link', 'allow-search-document', 'allow-list-documents', 'allow-select-document', 'allow-close-document']);
  const main = read('src/main.ts');
  assert.match(main, /disposeLinks\?\.\(\);\s*frame\?\.remove\(\)/);
  assert.match(main, /zoom\.attach\(child\);\s*search\.attach\(child\.contentDocument!, saved\?\.search\)/);
});
