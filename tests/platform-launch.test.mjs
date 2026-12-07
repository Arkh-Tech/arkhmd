import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

const read = (name) => readFileSync(new URL(`../${name}`, import.meta.url), 'utf8');

test('macOS file events feed the bounded native launch flow', () => {
  const lib = read('src-tauri/src/lib.rs');
  const startup = read('src-tauri/src/startup.rs');
  assert.match(lib, /#\[cfg\(target_os = "macos"\)\]\s*app\.run\([\s\S]*RunEvent::Opened \{ urls, \.\. \}[\s\S]*startup::opened\(app, &urls\)/);
  assert.match(startup, /submit_launch\(app, opened_request\(urls\)\)/);
  assert.match(startup, /submit_launch\(app, forwarded_request\(args, cwd\)\)/);
  assert.match(startup, /\.to_file_path\(\)/);
  assert.match(startup, /url\.scheme\(\) != "file"/);
});

test('native integration keeps distribution disabled and reader IPC narrow', () => {
  const config = JSON.parse(read('src-tauri/tauri.conf.json'));
  assert.equal(config.identifier, 'br.com.arkhtech.arkhmd');
  assert.equal(config.bundle.active, false);
  assert.deepEqual(JSON.parse(read('src-tauri/capabilities/main.json')).permissions,
    ['allow-render-example', 'allow-open-document-dialog', 'allow-open-external-link', 'allow-search-document', 'allow-list-documents', 'allow-select-document', 'allow-close-document', 'allow-get-settings', 'allow-save-settings', 'allow-get-graphics', 'allow-save-graphics', 'allow-get-recent', 'allow-open-recent', 'allow-remove-recent', 'allow-clear-recent', 'allow-set-recent-enabled', 'allow-check-document-change', 'allow-reload-document', 'allow-get-auto-reload', 'allow-set-auto-reload', 'allow-auto-reload-document', 'allow-get-session-restore', 'allow-set-session-restore', 'allow-checkpoint-session']);
});

test('future bundle associations are limited to the supported Markdown extensions', () => {
  const config = JSON.parse(read('src-tauri/tauri.conf.json'));
  assert.deepEqual(config.bundle.fileAssociations, [{
    ext: ['md', 'markdown'],
    name: 'ArkhMD.Markdown',
    description: 'Markdown document',
    mimeType: 'text/markdown',
    role: 'Viewer',
    rank: 'Alternate',
    contentTypes: ['net.daringfireball.markdown', 'public.markdown'],
  }]);
  const supported = [...read('src-tauri/src/document.rs').matchAll(/extension\.eq_ignore_ascii_case\("([^"]+)"\)/g)]
    .map((match) => match[1]);
  assert.deepEqual([...config.bundle.fileAssociations[0].ext].sort(), supported.sort());
  assert.match(read('scripts/register-linux.py'), /MimeType=text\/markdown;/);
});

test('development build remains installer-free and keeps approved application icons', () => {
  const config = JSON.parse(read('src-tauri/tauri.conf.json'));
  const pkg = JSON.parse(read('package.json'));
  assert.equal(config.bundle.active, false);
  assert.equal(config.version, '0.1.0');
  assert.equal(pkg.scripts['desktop:build'], 'cargo tauri build --no-bundle');
  assert.equal(config.app.enableGTKAppId, true);
  assert.deepEqual(config.bundle.icon, ['icons/32x32.png', 'icons/128x128.png',
    'icons/128x128@2x.png', 'icons/icon.ico', 'icons/icon.icns']);
  for (const icon of config.bundle.icon) readFileSync(new URL(`../src-tauri/${icon}`, import.meta.url));
});
