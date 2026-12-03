import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
const read = (name) => readFileSync(new URL(`../${name}`, import.meta.url), 'utf8');

test('HTTP dependency uses only Rust, without plugin commands or network capabilities', () => {
  assert.match(read('src-tauri/Cargo.toml'), /tauri-plugin-http = \{ version = "=2\.10\.0", default-features = false, features = \["rustls-tls", "blocking"\] \}/);
  assert.doesNotMatch(read('src-tauri/src/lib.rs'), /tauri_plugin_http::init/);
  assert.doesNotMatch(read('src-tauri/capabilities/main.json'), /"http:|"fs:/);
  assert.doesNotMatch(read('package.json'), /@tauri-apps\/plugin-http/);
  assert.match(read('src/viewer.html'), /connect-src 'none'/);
});

test('native discovery precedes consent and fetch; HTTP policy is explicit', () => {
  const native = read('src-tauri/src/drop_file.rs');
  const policy = read('src-tauri/src/renderer/remote_images.rs');
  assert.match(native, /render_selected_with_resources\(&name, &text, None, Some\(Arc::clone\(&remote\)\)\)\?[\s\S]*\.blocking_show\(\)[\s\S]*\.authorize\(\)/);
  assert.match(policy, /\.no_proxy\(\)[\s\S]*\.redirect\(redirect::Policy::none\(\)\)[\s\S]*\.resolve_to_addrs\(domain, &addresses\)/);
  assert.match(policy, /addresses\.contains\(&response\.remote_addr\(\)\?\)/);
  assert.match(policy, /\.timeout\(timeout\)/);
});
