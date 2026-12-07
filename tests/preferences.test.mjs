import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createPreferences, readPreferences } from '../dist/components/preferences.js';
import { themes } from '../dist/components/themes.js';

const tick = () => new Promise(resolve => setImmediate(resolve));
const pref = (theme, zoom) => ({ theme, zoom });
function deferred() {
  let resolve, reject;
  const promise = new Promise((ok, fail) => { resolve = ok; reject = fail; });
  return { promise, resolve, reject };
}
function harness(load = async () => ['charm-light', 140]) {
  const writes = [], reports = [], applied = [];
  let controller;
  controller = createPreferences({ load, save(value) {
    const pending = deferred();
    writes.push({ value, ...pending });
    return pending.promise;
  } }, value => {
    applied.push(value);
    controller.update(value.theme, value.zoom); // restoring presentation must not save
  }, state => reports.push(state));
  return { controller, writes, reports, applied };
}

test('preferences transport accepts only finite supported snapshots', () => {
  for (const theme of themes) for (let zoom = 80; zoom <= 160; zoom += 10) {
    assert.deepEqual(readPreferences([theme, zoom]), pref(theme, zoom));
  }
  for (const invalid of [null, {}, ['arkh-dark'], ['arkh-dark', 100, 'extra'],
    ['unknown', 100], ['arkh-dark', 85], ['arkh-dark', '100'], ['arkh-dark', Infinity]]) {
    assert.throws(() => readPreferences(invalid));
  }
});

test('startup applies stored settings once, without saving on initialization or no-op', async () => {
  const h = harness();
  h.controller.update('arkh-dark', 100);
  await h.controller.initialize();
  await h.controller.initialize();
  h.controller.update('charm-light', 140);
  assert.deepEqual(h.applied, [pref('charm-light', 140)]);
  assert.deepEqual(h.reports, ['loading', 'ready']);
  assert.equal(h.writes.length, 0);
});

test('rapid theme and zoom changes serialize writes and coalesce to latest snapshot', async () => {
  const h = harness();
  await h.controller.initialize();
  h.controller.update('arkh-dark', 140);
  h.controller.update('arkh-dark', 150);
  h.controller.update('charm-dark', 160);
  assert.equal(h.writes.length, 1);
  assert.deepEqual(h.writes[0].value, pref('arkh-dark', 140));
  h.writes[0].resolve(); await tick();
  assert.equal(h.writes.length, 2);
  assert.deepEqual(h.writes[1].value, pref('charm-dark', 160));
  assert.equal(h.reports.at(-1), 'saving');
  h.writes[1].resolve(); await tick();
  assert.equal(h.reports.at(-1), 'saved');
  h.controller.update('charm-dark', 160);
  assert.equal(h.writes.length, 2);
});

test('failed initial read disables persistence for this session', async () => {
  for (const load of [async () => { throw Error('unavailable'); }, async () => ['unknown', 100]]) {
    const h = harness(load);
    await h.controller.initialize();
    h.controller.update('arkh-light', 160);
    h.controller.retry();
    assert.equal(h.applied.length, 0);
    assert.equal(h.writes.length, 0);
    assert.equal(h.reports.at(-1), 'load-error');
  }
});

test('write failure never reports saved; explicit retry saves newest state', async () => {
  const h = harness();
  await h.controller.initialize();
  h.controller.update('arkh-light', 80);
  h.writes[0].reject(Error('I/O')); await tick();
  assert.equal(h.reports.at(-1), 'save-error');
  assert.equal(h.writes.length, 1);
  h.controller.retry();
  assert.deepEqual(h.writes[1].value, pref('arkh-light', 80));
  h.writes[1].resolve(); await tick();
  assert.equal(h.reports.at(-1), 'saved');
});

test('newer change survives an older failed write, including return to initial values', async () => {
  const h = harness();
  await h.controller.initialize();
  h.controller.update('arkh-light', 80);
  h.controller.update('charm-light', 140);
  h.writes[0].reject(Error('transport')); await tick();
  assert.equal(h.writes.length, 2);
  assert.deepEqual(h.writes[1].value, pref('charm-light', 140));
  h.writes[1].resolve(); await tick();
  assert.equal(h.reports.at(-1), 'saved');
});

test('trusted parent restores preferences before rendering the first document', () => {
  const read = path => readFileSync(new URL(`../${path}`, import.meta.url), 'utf8');
  const main = read('src/main.ts');
  assert.match(main, /theme!\.disabled = true;[\s\S]*?await preferences\.initialize\(\);[\s\S]*?await renderInitialDocument\(\)/);
  assert.match(main, /preferences\.update\(value, zoom\.getValue\(\)\)/);
  assert.match(main, /preferences\.update\(root\.dataset\.theme \?\? 'arkh-dark', zoom\.getValue\(\)\)/);
  assert.match(main, /preferenceRetry\.addEventListener\('click', preferences\.retry\)/);
  assert.match(read('src/components/zoom.ts'), /refresh\(\);\s*changed\(\);\s*return true/);
  assert.doesNotMatch(read('src/components/preferences.ts'), /localStorage|sessionStorage|document\.|window\.|innerHTML/);
  assert.match(read('src/components/preferences.ts'), /invoke\('save_settings', \{ theme: value\.theme, zoom: value\.zoom \}\)/);
});
