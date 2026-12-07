import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { readSessionSnapshot } from '../dist/components/documents.js';
const read = name => readFileSync(new URL(`../${name}`, import.meta.url), 'utf8');
const content = ['<h1>Um</h1>', ['https://one.example/']];

test('session snapshot accepts stable distinct IDs and validates the active payload', () => {
  const entries = [[1, 'README.md'], [2, 'README.md']];
  assert.deepEqual(readSessionSnapshot([entries, 2, ['README.md', content]]),
    { entries, active: 2, name: 'README.md', rendered: content });
  assert.equal(readSessionSnapshot([[], null, ['welcome.md', content]]).active, null);
  for (const invalid of [
    [entries, 3, ['README.md', content]], [entries, null, ['welcome.md', content]],
    [[[1, 'a'], [1, 'b']], 1, ['a', content]],
    [[[0, 'a']], 0, ['a', content]], [[[1.1, 'a']], 1.1, ['a', content]],
    [entries, 1, ['other.md', content]], [entries, 1, ['README.md', ['bad']]],
    [[], 1, ['README.md', content]],
  ]) assert.throws(() => readSessionSnapshot(invalid));
});

test('session commands accept only IDs, share native read guard, and close memory only', () => {
  const commands = read('src-tauri/src/session_commands.rs');
  const lib = read('src-tauri/src/lib.rs');
  const build = read('src-tauri/build.rs');
  for (const name of ['list_documents', 'select_document', 'close_document']) {
    assert.match(lib, new RegExp(`session_commands::${name}`));
    assert.match(build, new RegExp(`"${name}"`));
  }
  assert.match(commands, /fn select_document\(app: AppHandle, id: u32\)/);
  assert.match(commands, /fn close_document\(app: AppHandle, id: u32\)/);
  assert.equal(commands.match(/begin_session_change\(\)/g)?.length, 2);
  assert.doesNotMatch(commands, /std::fs|PathBuf|remove_file|\.eval\(/);
  const core = read('src-tauri/src/session.rs');
  assert.match(core, /entries\.remove\(index\)/);
  assert.match(core, /self\.bytes -= payload_bytes/);
  assert.match(core, /self\.next_id = id\s*\.checked_add\(1\)/);
});
