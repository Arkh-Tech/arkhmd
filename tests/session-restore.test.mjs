import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createRestoreController, readRestore, readingProgress, restoreProgress } from '../dist/components/session-restore.js';
const read = path => readFileSync(new URL(`../${path}`, import.meta.url), 'utf8');

test('checkpoint values are bounded, opaque and proportional', () => {
  assert.deepEqual(readRestore([true, [[1, 750], [2, 0]]]), {enabled: true, positions: [[1,750],[2,0]]});
  for (const value of [[true, [[0,0]]], [true, [[1,1001]]], [true, [[1,0],[1,1]]], [true, [['a.md',0]]], ['true', []], [true, Array.from({length:65}, (_, i)=>[i+1,0])]]) {
    assert.throws(() => readRestore(value));
  }
  assert.equal(readingProgress(450, 900), 500);
  assert.equal(readingProgress(-20, 900), 0);
  assert.equal(readingProgress(1100, 900), 1000);
  assert.equal(readingProgress(100, 0), 0);
  const doc = {scrollingElement:{scrollHeight:2100,clientHeight:100,scrollTop:0}};
  restoreProgress(doc, 750);
  assert.equal(doc.scrollingElement.scrollTop, 1500);
});

test('disabled policy never checkpoints; successful opt-in captures session, disable stops writes', async () => {
  const calls=[], states=[];
  let snapshot={active:1,positions:[[1,250]]};
  const controller=createRestoreController({load:async()=>[false,[]], policy:async(...args)=>calls.push(['policy',...args]), checkpoint:async args=>calls.push(['checkpoint',args])},()=>snapshot,(...args)=>states.push(args));
  assert.deepEqual(await controller.initialize(),[]);
  await controller.checkpoint(); assert.deepEqual(calls,[]);
  await controller.update(true);
  assert.deepEqual(calls,[['policy',true,[[1,250]]]]);
  await controller.checkpoint(); assert.equal(calls.length,1);
  snapshot={active:1,positions:[[1,300]]}; await controller.checkpoint(); await controller.checkpoint();
  assert.deepEqual(calls.at(-1),['checkpoint',[[1,300]]]);
  await controller.update(false); snapshot={active:null,positions:[]}; await controller.checkpoint();
  assert.equal(calls.length,3); assert.deepEqual(states.at(-1),[false,'saved']);
});

test('serialized writes keep the latest state; failures do not loop and retry is explicit', async () => {
  let snapshot={active:1,positions:[[1,100]]}, release, fail=false, calls=0;
  const states=[];
  const controller=createRestoreController({load:async()=>[true,[[1,100]]],policy:async()=>{throw Error('disk')},checkpoint:async()=>{
    calls++; if(fail) throw Error('disk'); if(calls===1) await new Promise(r=>release=r);
  }},()=>snapshot,(...args)=>states.push(args));
  assert.deepEqual(await controller.initialize(),[[1,100]]);
  const first=controller.checkpoint(); snapshot={active:2,positions:[[1,100],[2,0]]}; await controller.checkpoint(); assert.equal(calls,1);
  release(); await first; await controller.checkpoint(); assert.equal(calls,2);
  fail=true; snapshot={active:2,positions:[[1,100],[2,50]]}; await controller.checkpoint(); await controller.checkpoint(); assert.equal(calls,3);
  assert.deepEqual(states.at(-1),[true,'save-error']); fail=false; await controller.checkpoint(true); assert.equal(calls,4);
  await controller.update(false); assert.deepEqual(states.at(-1),[true,'policy-error']);
});

test('native startup consumes saved session once only without explicit launch; restore is resource-free', () => {
  const startup=read('src-tauri/src/startup.rs');
  assert.match(startup,/Some\(Ok\(Some\(path\)\)\)\s*=>\s*path/);
  assert.match(startup,/Some\(Ok\(None\)\)\s*=>\s*\{[\s\S]*?restore_saved_session/);
  const native=read('src-tauri/src/drop_file.rs');
  const restore=native.slice(native.indexOf('fn restore_saved_session('),native.indexOf('fn render_startup('));
  assert.match(restore,/begin_session_change\(\)\?/);
  assert.match(restore,/load_reading_session\(\)/);
  assert.match(restore,/file_identity\(&path\)\?\s*!=\s*path/);
  assert.match(restore,/render_selected_with_resources\(\s*&name\s*,\s*&text\s*,\s*None\s*,\s*None\s*,?\s*\)/);
  assert.doesNotMatch(restore,/render_native\(|record_recent\(|\.dialog\(|LocalImages::new|RemoteImages::default/);
  const commands=read('src-tauri/src/reading_session_commands.rs');
  assert.match(commands,/fn\s+checkpoint_session\s*\(\s*app\s*:\s*AppHandle\s*,\s*positions\s*:\s*Vec<\(u32\s*,\s*u16\)>\s*,?\s*\)/);
  assert.match(read('src-tauri/src/session.rs'),/positions\.len\(\)\s*!=\s*self\.entries\.len\(\)/);
  assert.match(read('src/index.html'),/id="session-restore-enabled" type="checkbox" disabled/);
  for(const command of ['get_session_restore','set_session_restore','checkpoint_session']) {
    assert.ok(read('src-tauri/build.rs').includes(`"${command}"`));
    assert.ok(read('src-tauri/src/lib.rs').includes(`reading_session_commands::${command}`));
    assert.ok(JSON.parse(read('src-tauri/capabilities/main.json')).permissions.includes('allow-'+command.replaceAll('_','-')));
  }
});


test('failed opt-out stays visible during polling and retry repeats opt-out, not checkpoint', async () => {
  const calls = [], states = [];
  let fail = true;
  let snapshot = {active:1, positions:[[1,100]]};
  const controller = createRestoreController({load:async()=>[true, [[1,100]]],
    policy:async(value, positions)=>{calls.push(['policy',value,positions]); if(fail) throw Error('disk');},
    checkpoint:async positions=>calls.push(['checkpoint',positions])},()=>snapshot,(...args)=>states.push(args));
  await controller.initialize();
  await controller.update(false);
  snapshot = {active:1, positions:[[1,800]]};
  await controller.checkpoint(); await controller.checkpoint(true);
  assert.deepEqual(states.at(-1),[true,'policy-error']);
  assert.equal(calls.length,1);
  fail = false;
  await controller.retry(); await controller.checkpoint();
  assert.deepEqual(calls,[['policy',false,[[1,100]]],['policy',false,[[1,800]]]]);
  assert.deepEqual(states.at(-1),[false,'saved']);
});

test('failed opt-in can be retried even while the confirmed preference is disabled', async () => {
  const calls = [], states = [];
  let fail = true;
  const controller = createRestoreController({load:async()=>[false,[]],
    policy:async value=>{calls.push(value); if(fail) throw Error('disk');},
    checkpoint:async()=>assert.fail('unexpected checkpoint')},()=>({active:null,positions:[]}),( ...args)=>states.push(args));
  await controller.initialize(); await controller.update(true);
  assert.deepEqual(states.at(-1),[false,'policy-error']);
  await controller.checkpoint();
  fail = false; await controller.retry(); await controller.checkpoint();
  assert.deepEqual(calls,[true,true]);
  assert.deepEqual(states.at(-1),[true,'saved']);
});
