import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

const read = (name) => readFileSync(new URL(`../${name}`, import.meta.url), 'utf8');

test('single instance registers before other plugins, with only specific reader permissions', () => {
  const lib = read('src-tauri/src/lib.rs');
  assert.match(read('src-tauri/Cargo.toml'), /tauri-plugin-single-instance = "=2\.5\.4"/);
  assert.ok(lib.indexOf('tauri_plugin_single_instance::init(startup::forwarded)') >= 0);
  assert.ok(lib.indexOf('tauri_plugin_single_instance::init(startup::forwarded)') < lib.indexOf('tauri_plugin_dialog::init()'));
  assert.deepEqual(JSON.parse(read('src-tauri/capabilities/main.json')).permissions,
    ['allow-render-example', 'allow-open-document-dialog', 'allow-open-external-link', 'allow-search-document', 'allow-list-documents', 'allow-select-document', 'allow-close-document', 'allow-get-settings', 'allow-save-settings', 'allow-get-graphics', 'allow-save-graphics', 'allow-get-recent', 'allow-open-recent', 'allow-remove-recent', 'allow-clear-recent', 'allow-set-recent-enabled', 'allow-check-document-change', 'allow-reload-document', 'allow-get-auto-reload', 'allow-set-auto-reload', 'allow-auto-reload-document', 'allow-get-session-restore', 'allow-set-session-restore', 'allow-checkpoint-session']);
  assert.equal(JSON.parse(read('package.json')).dependencies['@tauri-apps/plugin-single-instance'], undefined);
});

test('forwarded paths reuse native reading and startup delivery is bounded', () => {
  const native = read('src-tauri/src/startup.rs');
  const main = read('src/main.ts');
  assert.match(native, /cwd\.join\(path\)/);
  assert.match(native, /drop_file::handle_forwarded\(window, &\[path\]\)/);
  assert.match(native, /pending: Option<Result<PathBuf, String>>/);
  assert.match(native, /run_on_main_thread/);
  assert.match(native, /window\.unminimize\(\)/);
  assert.match(native, /window\.set_focus\(\)/);
  assert.match(main, /if\s*\(!value\)\s*\{\s*drainNativeEvents\(\)/);
  assert.match(main, /'changed' in detail && detail.changed === true[\s\S]*pendingNativeDocument = true/);
  assert.match(read('src-tauri/src/drop_file.rs'), /if report_busy \{[\s\S]*deliver_error/);
});

test('GTK application identity matches the existing desktop registration', () => {
  const config = JSON.parse(read('src-tauri/tauri.conf.json'));
  assert.equal(config.app.enableGTKAppId, true);
  assert.ok(read('scripts/register-linux.py').includes(`${config.identifier}.desktop`));
  assert.equal(config.bundle.active, false);
  assert.equal(config.app.withGlobalTauri, false);
});
