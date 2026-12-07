import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
const read = path => readFileSync(new URL(`../${path}`, import.meta.url), 'utf8');

test('Rust preference IDs, defaults and zoom choices agree with existing UI', () => {
  const rust = read('src-tauri/src/settings.rs');
  const themes = [...read('src/components/themes.ts').matchAll(/'(arkh-dark|arkh-light|charm-dark|charm-light)'/g)].map(match => match[1]);
  assert.equal(themes.length, 4);
  assert.deepEqual([...rust.matchAll(/Self::\w+ => "((?:arkh|charm)-(?:dark|light))"/g)].map(match => match[1]), themes);
  assert.match(rust, /#\[default\]\s+ArkhDark/);
  const zoom = read('src/components/zoom.ts');
  const min = Number(zoom.match(/const MIN = (\d+)/)[1]);
  const max = Number(zoom.match(/const MAX = (\d+)/)[1]);
  const step = Number(zoom.match(/const STEP = (\d+)/)[1]);
  const def = Number(zoom.match(/const DEFAULT = (\d+)/)[1]);
  assert.deepEqual(rust.match(/matches!\(zoom, ([\d |]+)\)/)[1].split(' | ').map(Number),
    Array.from({ length: (max - min) / step + 1 }, (_, i) => min + i * step));
  assert.match(rust, new RegExp(`zoom: ${def},`));
});

test('settings startup resolves only native app configuration and exposes narrow typed commands', () => {
  const lib = read('src-tauri/src/lib.rs');
  assert.match(lib, /pub mod settings;/);
  const setup = lib.match(/\.setup\(\|app\| \{([\s\S]*?)\n        \}\)/)[1];
  assert.match(setup, /let directory = app\.path\(\)\.app_config_dir\(\)\.ok\(\);/);
  assert.match(setup, /SettingsStore::new\(directory\.clone\(\)\)/);
  assert.doesNotMatch(setup, /settings\.load\(\)/);
  assert.match(setup, /app\.manage\(settings\)/);
  assert.doesNotMatch(setup, /\.save\(|create_dir|write_all/);
  assert.doesNotMatch(read('src-tauri/src/settings.rs'), /#\[tauri::command\]/);
  for (const command of ['get_settings', 'save_settings']) assert.ok(read('src-tauri/build.rs').includes(`"${command}"`));
  assert.doesNotMatch(read('src/main.ts'), /(?:get|save|load|update)_settings|localStorage|sessionStorage/);
  assert.match(lib, /settings_commands::get_settings,\s*settings_commands::save_settings/);
  const commands = read('src-tauri/src/settings_commands.rs');
  assert.match(commands, /fn save_settings\(app: AppHandle, theme: String, zoom: u16\)/);
  assert.match(commands, /Theme::from_id\(theme\)/);
  assert.match(commands, /Settings::new\(theme, zoom\)/);
  assert.doesNotMatch(commands, /PathBuf|std::fs|eval\(/);
});
