import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { readRecent } from '../dist/components/recent.js';
const read = path => readFileSync(new URL(`../${path}`, import.meta.url), 'utf8');

test('recent metadata is bounded and validated, disabled history cannot expose entries', () => {
  assert.deepEqual(readRecent([true, [[1, 'ação.md', '/tmp/a']], false]), {enabled: true, entries: [[1, 'ação.md', '/tmp/a']], recordFailed: false});
  assert.deepEqual(readRecent([false, [], false]), {enabled: false, entries: [], recordFailed: false});
  assert.equal(readRecent([true, [], true]).recordFailed, true);
  for (const value of [null, [true, []], [false, [[1, 'a.md', '/a']], false], [true, [[0, 'a.md', '/a']], false], [true, [[1, 'a.md', '/a'], [1, 'b.md', '/b']], false], [true, [[1, '', '/a']], false], [true, Array.from({length:21}, (_, i) => [i+1, 'a.md', '/a']), false]]) assert.throws(() => readRecent(value));
});

test('recent commands never accept arbitrary filesystem paths; opening reuses native guards and validation', () => {
  const commands = read('src-tauri/src/recent_commands.rs');
  const drop = read('src-tauri/src/drop_file.rs');
  assert.match(commands, /\bfn\s+open_recent\s*\(\s*app\s*:\s*AppHandle\s*,\s*id\s*:\s*u32\s*,?\s*\)/);
  assert.match(commands, /drop_file::reopen_recent\(&window, id\)/);
  assert.match(drop, /fn reopen_recent[\s\S]*?begin_session_change\(\)\?[\s\S]*?\.path\(id\)\?[\s\S]*?open_in_session\(webview, &\[path\]\)\?/);
  assert.doesNotMatch(commands, /PathBuf|std::fs|eval\(/);
  assert.match(drop, /documents\s*\.\s*insert\(\s*key\.clone\(\)\s*,\s*document\s*,\s*Some\(stamp\)\s*,?\s*\)\?;\s*drop\(documents\);\s*record_recent/);
  for (const name of ['get_recent', 'open_recent', 'remove_recent', 'clear_recent', 'set_recent_enabled']) {
    assert.ok(read('src-tauri/build.rs').includes(`"${name}"`));
    assert.ok(read('src-tauri/src/lib.rs').includes(`recent_commands::${name}`));
    assert.ok(JSON.parse(read('src-tauri/capabilities/main.json')).permissions.includes('allow-'+name.replaceAll('_','-')));
  }
});

test('history uses local bounded store and trusted text-only controls outside the iframe', () => {
  const store = read('src-tauri/src/settings/recent.rs');
  assert.match(store, /const MAX_ENTRIES: usize = 20;/);
  assert.match(store, /const MAX_BYTES: usize = 128 \* 1024;/);
  assert.match(store, /read_config_bounded\(directory, FILE, MAX_BYTES\)/);
  assert.match(store, /\bif\s+!enabled\s*\{\s*history\.entries\.clear\(\s*\)\s*;\s*\}/);
  assert.doesNotMatch(store, /remove_file\(&?entry\.path|remove_file\(&?path\)/);
  const html = read('src/index.html');
  assert.match(html, /id="recent-panel"[\s\S]*?id="recent-list"[\s\S]*?id="reading-surface"/);
  assert.match(html, /id="recent-enabled" type="checkbox"/);
  assert.match(read('src/main.ts'), /recent\.setWelcome\(snapshot\.active === null\)/);
  assert.doesNotMatch(read('src/components/recent.ts'), /innerHTML|localStorage|sessionStorage/);
});
