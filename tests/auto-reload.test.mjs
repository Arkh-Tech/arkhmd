import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createReloadPreference } from '../dist/components/reload-preference.js';
const read = path => readFileSync(new URL(`../${path}`, import.meta.url), 'utf8');

test('automatic reload preference is applied only after successful persistence', async () => {
  const applied = [], states = [], saves = [];
  let resolve;
  const preference = createReloadPreference({load: async () => false, save: value => {
    saves.push(value); return new Promise(r => {resolve = r;});
  }}, value => applied.push(value), (value, status) => states.push([value,status]));
  await preference.update(true);
  assert.deepEqual(saves, []);
  await preference.initialize();
  assert.deepEqual(applied, [false]);
  const saving = preference.update(true);
  assert.deepEqual(states.at(-1), [false, 'saving']);
  await preference.update(true);
  assert.deepEqual(saves, [true]);
  assert.deepEqual(applied, [false]);
  resolve(); await saving;
  assert.deepEqual(applied, [false,true]);
  assert.deepEqual(states.at(-1), [true,'saved']);
});

test('invalid or unavailable preference retains manual mode; write failure retains last saved choice', async () => {
  for (const load of [async () => 'true', async () => {throw Error('disk');}]) {
    const applied = [], states = [];
    const preference = createReloadPreference({load, save: async () => assert.fail('unexpected save')},
      value => applied.push(value), (value,status) => states.push([value,status]));
    await preference.initialize(); await preference.update(true);
    assert.deepEqual(applied, []);
    assert.deepEqual(states.at(-1), [false,'load-error']);
  }
  const applied = [], states = [];
  const preference = createReloadPreference({load: async () => true, save: async () => {throw Error('disk');}},
    value => applied.push(value), (value,status) => states.push([value,status]));
  await preference.initialize(); await preference.update(false);
  assert.deepEqual(applied, [true]);
  assert.deepEqual(states.at(-1), [true,'save-error']);
});

test('native automatic path is opt-in, active-ID only, offline and preserves the session budget', () => {
  const native = read('src-tauri/src/drop_file.rs');
  const auto = native.slice(native.indexOf('fn auto_reload_active('), native.indexOf('fn restore_saved_session('));
  assert.match(auto, /begin_session_change\(\)\?/);
  assert.match(auto, /\.load_auto_reload\(\)/);
  assert.match(auto, /active_file\(id\)\?/);
  assert.match(auto, /if\s+!allows_automatic_reload\(&text\)\s*\{\s*return Ok\(None\);/);
  assert.match(auto, /render_selected_with_resources\(\s*&name\s*,\s*&text\s*,\s*None\s*,\s*None\s*,?\s*\)\?/);
  assert.match(auto, /replace_active\(\s*id\s*,\s*\(name,\s*rendered\)\s*,\s*Some\(stamp\)\s*,?\s*\)\?/);
  assert.doesNotMatch(auto, /render_native\(|\.dialog\(|LocalImages::new|RemoteImages::default|record_recent\(/);
  const policy = read('src-tauri/src/settings/reload.rs');
  assert.match(policy, /None\s*=>\s*Ok\(false\)/);
  const commands = read('src-tauri/src/auto_reload_commands.rs');
  assert.match(commands, /fn\s+auto_reload_document\s*\(\s*app\s*:\s*AppHandle\s*,\s*id\s*:\s*u32\s*,?\s*\)/);
  for (const name of ['get_auto_reload','set_auto_reload','auto_reload_document']) {
    assert.ok(read('src-tauri/build.rs').includes(`"${name}"`));
    assert.ok(read('src-tauri/src/lib.rs').includes(`auto_reload_commands::${name}`));
    assert.ok(JSON.parse(read('src-tauri/capabilities/main.json')).permissions.includes('allow-'+name.replaceAll('_','-')));
  }
  assert.match(read('src/main.ts'), /if \(!automatic && !busy\) reloadUI\.focus\(\)/);
  assert.match(read('src/index.html'), /id="auto-reload-enabled" type="checkbox" disabled/);
});

test('automatic scheduling only reacts to a newly reported changed state, not repeated polls', async () => {
  const {createChangeMonitor} = await import('../dist/components/reload.js');
  let status = 'changed', enabled = false, attempts = 0;
  const monitor = createChangeMonitor(async () => status, () => true, current => {
    if (enabled && current === 'changed') attempts++;
  });
  monitor.setActive(1); await monitor.poll(); assert.equal(attempts,0);
  enabled = true; monitor.setActive(1,true); await monitor.poll(); await monitor.poll();
  assert.equal(attempts,1);
  monitor.ignore(); await monitor.poll(); assert.equal(attempts,1);
  status = 'unavailable'; await monitor.poll(); assert.equal(attempts,1);
  status = 'changed'; await monitor.poll(); await monitor.poll(); assert.equal(attempts,2);
  monitor.setActive(2); await monitor.poll(); assert.equal(attempts,3);
  enabled = false; monitor.setActive(2,true); await monitor.poll(); assert.equal(attempts,3);
});
