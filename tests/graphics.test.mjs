import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { readGraphics, isGraphicsMode } from '../dist/components/graphics.js';
const read = path => readFileSync(new URL(`../${path}`, import.meta.url), 'utf8');

test('graphics status accepts only supported finite modes and explicit recovery flag', () => {
  for (const mode of ['system', 'dmabuf', 'compositing']) {
    assert.ok(isGraphicsMode(mode));
    assert.deepEqual(readGraphics([true, mode, mode, false]), { supported: true, active: mode, saved: mode, override: false });
  }
  assert.deepEqual(readGraphics([true, 'custom', null, true]), { supported: true, active: 'custom', saved: null, override: true });
  assert.equal(readGraphics([false, 'system', null, false]).supported, false);
  for (const value of [null, [], [true, 'bad', null, false], [true, 'system', 'custom', false], [true, 'system', null, 'false'], [1, 'system', null, false], [true, 'system', null, false, 1]]) {
    assert.throws(() => readGraphics(value));
  }
  assert.equal(isGraphicsMode('custom'), false);
});

test('Linux prepares its own environment before Tauri and preserves legacy fallback', () => {
  const main = read('src-tauri/src/main.rs');
  const rust = read('src-tauri/src/settings/graphics.rs');
  const appId = JSON.parse(read('src-tauri/tauri.conf.json')).identifier;
  assert.match(main, /#\[cfg\(target_os = "linux"\)\]\s*arkhmd_lib::settings::graphics::prepare\(\);\s*arkhmd_lib::run\(\)/);
  assert.ok(rust.includes(`const APP_ID: &str = "${appId}";`));
  assert.match(rust, /override_mode\(\)\.or_else\(/);
  assert.match(rust, /let Some\(mode\) = mode else \{\s*return\s*;?\s*\}/);
  assert.match(rust, /active_mode\(\) == mode\.as_str\(\)/);
  assert.match(rust, /env::current_exe\(\)/);
  assert.match(rust, /command\.args\(args\)\.env\(PREPARED, pid\)/);
  assert.match(rust, /command\.exec\(\)/);
  assert.match(rust, /env_remove\(DMABUF\)\.env_remove\(COMPOSITING\)/);
  assert.doesNotMatch(rust, /unsafe\s*\{|env::(?:set_var|remove_var)\(/);
  assert.match(rust, /config_directory\(\)\.as_deref\(\) != Some\(directory\)/);
  assert.match(rust, /const FILE: &str = "graphics.conf"/);
  assert.match(rust, /read_profile\(directory\)\?;\s*fs::create_dir_all/);
});

test('graphics IPC is finite, restart-only, and not exposed to the reader', () => {
  const html = read('src/index.html');
  const commands = read('src-tauri/src/settings_commands.rs');
  const lib = read('src-tauri/src/lib.rs');
  const build = read('src-tauri/build.rs');
  assert.deepEqual([...html.matchAll(/name="graphics-mode" value="([^\"]+)"/g)].map(m => m[1]), ['system', 'dmabuf', 'compositing']);
  assert.match(html, /id="graphics-options"[^>]*disabled/);
  assert.match(html, /id="graphics-apply"[^>]*disabled/);
  assert.match(html, /id="graphics-status" role="status"/);
  assert.match(commands, /fn save_graphics\(app: AppHandle, mode: String\)/);
  assert.match(commands, /graphics::Mode::from_id\(&mode\)/);
  assert.match(commands, /#\[cfg\(not\(target_os = "linux"\)\)\]/);
  for (const cmd of ['get_graphics', 'save_graphics']) {
    assert.ok(build.includes(`"${cmd}"`));
    assert.ok(lib.includes(`settings_commands::${cmd}`));
  }
  const ui = read('src/components/graphics.ts');
  assert.match(ui, /invoke\('save_graphics', \{ mode \}\)/);
  assert.match(ui, /await transport.save\(mode\)/);
  assert.doesNotMatch(ui, /localStorage|sessionStorage|innerHTML|window\.location|\.reload\(/);
  assert.doesNotMatch(read('src/viewer.html'), /graphics|<script/);
});
