import { cpSync, mkdirSync, rmSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { join } from 'node:path';
import { copyTauriModules } from './vendor-tauri.mjs';
const root = fileURLToPath(new URL('..', import.meta.url));
const out = join(root, 'dist');
rmSync(out, { recursive: true, force: true });
mkdirSync(out, { recursive: true });
const local = join(root, 'node_modules', 'typescript', 'bin', 'tsc');
// Explicit local compiler; no implicit downloads or global version changes.
execFileSync(process.execPath, [local, '-p', join(root, 'tsconfig.json')], { cwd: root, stdio: 'inherit' });
for (const path of ['index.html', 'styles.css', 'themes', 'assets', 'viewer.html', 'viewer.css']) {
  cpSync(join(root, 'src', path), join(out, path), { recursive: true });
}

// Preserve the official ESM module tree; vendor only at build time.
const api = join(root, 'node_modules', '@tauri-apps', 'api');
const vendor = join(out, 'vendor', 'tauri');
mkdirSync(vendor, { recursive: true });
copyTauriModules(api, vendor);
