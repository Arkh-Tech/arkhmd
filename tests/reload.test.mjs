import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createChangeMonitor, createReloadUI, readChangeStatus } from '../dist/components/reload.js';
const read = path => readFileSync(new URL(`../${path}`, import.meta.url), 'utf8');

test('only known change states are accepted and the active document is checked', async () => {
  for (const value of ['unchanged', 'changed', 'unavailable']) assert.equal(readChangeStatus(value), value);
  for (const value of [null, 1, 'missing', {}, ['changed']]) assert.throws(() => readChangeStatus(value));
  const calls = [], states = [];
  let response = 'changed', allowed = true;
  const monitor = createChangeMonitor(async id => { calls.push(id); return response; }, () => allowed, state => states.push(state));
  await monitor.poll();
  assert.deepEqual(calls, []);
  monitor.setActive(7);
  await monitor.poll();
  assert.equal(states.at(-1), 'changed');
  monitor.ignore();
  await monitor.poll();
  assert.equal(states.at(-1), 'unchanged');
  response = 'unavailable';
  await monitor.poll();
  assert.equal(states.at(-1), 'unavailable');
  allowed = false;
  await monitor.poll();
  assert.deepEqual(calls, [7, 7, 7]);
  monitor.setActive(null);
  assert.equal(states.at(-1), 'unchanged');
});

test('pending checks cannot leak across document changes or manual reloads', async () => {
  let resolve, calls = 0;
  const states = [];
  const monitor = createChangeMonitor(() => { calls++; return new Promise(r => resolve = r); }, () => true, state => states.push(state));
  monitor.setActive(1);
  const first = monitor.poll();
  await monitor.poll();
  assert.equal(calls, 1);
  monitor.setActive(2);
  resolve('changed'); await first;
  assert.equal(states.at(-1), 'unchanged');
  const second = monitor.poll();
  monitor.setActive(2, true);
  resolve('unavailable'); await second;
  assert.equal(states.at(-1), 'unchanged');
  const third = monitor.poll();
  resolve('changed'); await third;
  assert.equal(states.at(-1), 'changed');
});

test('transport errors do not falsely report missing files and can be retried', async () => {
  let fail = true;
  const states = [];
  const monitor = createChangeMonitor(async () => { if (fail) throw Error('IPC'); return 'changed'; }, () => true, state => states.push(state));
  monitor.setActive(1);
  await monitor.poll();
  assert.equal(states.at(-1), 'unchanged');
  fail = false;
  await monitor.poll();
  assert.equal(states.at(-1), 'changed');
});

test('reload IPC takes an active opaque ID; native consent and session budget remain mandatory', () => {
  const commands = read('src-tauri/src/reload_commands.rs');
  for (const name of ['check_document_change', 'reload_document']) {
    assert.match(commands, new RegExp(`fn\\s+${name}\\s*\\(\\s*app\\s*:\\s*AppHandle\\s*,\\s*id\\s*:\\s*u32\\s*,?\\s*\\)`));
    assert.match(read('src-tauri/src/lib.rs'), new RegExp(`reload_commands::${name}`));
    assert.match(read('src-tauri/build.rs'), new RegExp(`"${name}"`));
  }
  assert.doesNotMatch(commands, /PathBuf|File::open|\.eval\(/);
  const native = read('src-tauri/src/drop_file.rs');
  const reload = native.slice(native.indexOf('fn reload_active('), native.indexOf('fn reopen_recent('));
  assert.match(reload, /begin_session_change\(\)\?/);
  assert.match(reload, /active_file\(id\)\?/);
  assert.match(reload, /render_native\(\s*webview\s*,\s*std::slice::from_ref\(&path\)\s*,?\s*\)\?/);
  assert.match(reload, /replace_active\(\s*id\s*,\s*document\s*,\s*Some\(stamp\)\s*,?\s*\)\?/);
  const stamp = read('src-tauri/src/file_stamp.rs').split('#[cfg(test)]')[0];
  assert.match(stamp, /symlink_metadata\(\)/);
  assert.doesNotMatch(stamp, /File::open|read_to_end|read_to_string/);
  const main = read('src/main.ts');
  assert.match(main, /applySession\(snapshot, undefined, true\)/);
  assert.match(main, /captureReading\(frame\.contentDocument, search\.snapshot\(\)\)/);
});


test('reload polling runs only with an active document in a visible window', async () => {
  const oldWindow = globalThis.window, oldDocument = globalThis.document;
  const listeners = new Map(), timers = new Map(), calls = [];
  let seq = 0;
  const element = () => ({hidden: false, textContent: '', addEventListener() {}, focus() {}});
  const elements = new Map();
  globalThis.document = {
    hidden: false,
    querySelector(id) { if (!elements.has(id)) elements.set(id, element()); return elements.get(id); },
    addEventListener(type, listener) { listeners.set(type, listener); },
  };
  globalThis.window = {
    setInterval(fn, ms) { assert.equal(ms, 3000); timers.set(++seq, fn); return seq; },
    clearInterval(id) { timers.delete(id); },
  };
  try {
    const ui = createReloadUI(() => {}, () => true, async id => { calls.push(id); return 'unchanged'; });
    assert.equal(timers.size, 0);
    ui.setActive(7); assert.equal(timers.size, 1);
    ui.setActive(8); assert.equal(timers.size, 1);
    [...timers.values()][0](); await Promise.resolve();
    assert.deepEqual(calls, [8]);
    document.hidden = true; listeners.get('visibilitychange')(); assert.equal(timers.size, 0);
    document.hidden = false; listeners.get('visibilitychange')(); assert.equal(timers.size, 1);
    ui.setActive(null); assert.equal(timers.size, 0);
    listeners.get('visibilitychange')(); assert.equal(timers.size, 0);
  } finally { globalThis.window = oldWindow; globalThis.document = oldDocument; }
});
