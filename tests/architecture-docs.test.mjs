import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, existsSync } from 'node:fs';
const root = new URL('../', import.meta.url);
const read = path => readFileSync(new URL(path, root), 'utf8');

test('IPC reference contains exactly the declared application commands', () => {
  const manifest = read('src-tauri/build.rs').match(/\.commands\s*\(\s*&\[([\s\S]*?)\]/)[1];
  const commands = [...manifest.matchAll(/"(\w+)"/g)].map(m => m[1]).sort();
  const docs = read('docs/IPC.md').split('## Comandos registrados')[1].split('## Eventos nativos')[0];
  const documented = [...docs.matchAll(/^\| `([a-z_]+)` \|/gm)].map(m => m[1]).sort();
  assert.deepEqual(documented, commands);
});

test('current architecture and contribution guide reference existing project docs', () => {
  const current = read('docs/ARCHITECTURE.md').split('## Histórico de arquitetura')[0];
  assert.match(current, /referência vigente/);
  assert.match(current, /24 comandos/);
  assert.match(current, /sandbox="allow-same-origin"/);
  for (const [base, content] of [['docs/ARCHITECTURE.md', current], ['docs/IPC.md', read('docs/IPC.md')], ['CONTRIBUTING.md', read('CONTRIBUTING.md')]]) {
    for (const match of content.matchAll(/\[[^\]\n]+\]\(([^)\s]+\.md)\)/g)) {
      assert.ok(existsSync(new URL(match[1], new URL(base, root))), `${base}: ${match[1]}`);
    }
  }
});
