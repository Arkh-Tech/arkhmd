import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
const read = name => readFileSync(new URL(`../${name}`, import.meta.url), 'utf8');

test('native file, image and configuration reads share checked file metadata', () => {
  const guard = read('src-tauri/src/file_guard.rs');
  assert.match(guard, /file_attributes\(\)\s*&\s*0x400/);
  assert.match(guard, /before\.dev\(\)\s*!=\s*after\.dev\(\)/);
  assert.match(guard, /before\.ino\(\)\s*!=\s*after\.ino\(\)/);
  assert.match(guard, /same_file\(before,\s*&file\.metadata\(\)\?\)/);
  assert.match(guard, /same_file\(before,\s*&path\.symlink_metadata\(\)\?\)/);
  for (const file of ['drop_file.rs', 'settings.rs', 'renderer/local_images.rs']) {
    assert.match(read(`src-tauri/src/${file}`), /file_guard::open_checked\(/);
  }
  const images = read('src-tauri/src/renderer/local_images.rs');
  assert.match(images, /metadata\.nlink\(\)\s*!=\s*1/);
  assert.match(images, /canonical\.starts_with\(root\)/);
});

test('both image sources share bounded static-raster checks and remote policy', () => {
  const local = read('src-tauri/src/renderer/local_images.rs');
  const remote = read('src-tauri/src/renderer/remote_images.rs');
  assert.match(local, /"png"\s*=>\s*\("image\/png",\s*png_dimensions\(bytes\)\?\)/);
  assert.match(local, /"gif"\s*=>\s*\("image\/gif",\s*gif_dimensions\(bytes\)\?\)/);
  assert.match(local, /b"acTL"\s*\|\s*b"fcTL"\s*\|\s*b"fdAT"\s*=>\s*return None/);
  assert.match(local, /b"VP8X"\s*\|\s*b"ANIM"\s*\|\s*b"ANMF"\s*=>\s*return None/);
  assert.match(local, /canvas\.is_some_and\(\|size\|\s*size\s*!=\s*frame\)/);
  assert.match(remote, /raster_mime\(Path::new\(kind\),\s*&bytes\)/);
  assert.match(remote, /address\.port\(\)\s*!=\s*443/);
  assert.match(remote, /domain\s*==\s*"home\.arpa"/);
  assert.match(remote, /get_all\(header::CONTENT_ENCODING\)/);
  assert.match(remote, /get_all\(header::CONTENT_TYPE\)/);
});
