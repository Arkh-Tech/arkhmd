import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, writeFileSync, existsSync, rmSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { copyTauriModules } from '../scripts/vendor-tauri.mjs';

test('copies relative ESM dependencies and licenses while excluding declarations', () => {
  const root = mkdtempSync(join(tmpdir(), 'arkhmd-vendor-'));
  try {
    const api = join(root, 'api');
    const dest = join(root, 'dist', 'vendor');
    mkdirSync(join(api, 'external', 'tslib'), { recursive: true });
    writeFileSync(join(api, 'core.js'), 'export { helper } from "./external/tslib/tslib.es6.js";');
    writeFileSync(join(api, 'external', 'tslib', 'tslib.es6.js'), 'export const helper = 1;');
    writeFileSync(join(api, 'LICENSE_MIT'), 'fixture');
    writeFileSync(join(api, 'core.d.ts'), 'fixture');
    copyTauriModules(api, dest);
    assert.ok(existsSync(join(dest, 'core.js')));
    assert.ok(existsSync(join(dest, 'external', 'tslib', 'tslib.es6.js')));
    assert.ok(existsSync(join(dest, 'LICENSE_MIT')));
    assert.ok(!existsSync(join(dest, 'core.d.ts')));
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});
