import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, existsSync } from 'node:fs';
const root = new URL('../', import.meta.url);
const read = path => readFileSync(new URL(path, root), 'utf8');
const guides = ['docs/USER-GUIDE.pt-BR.md', 'docs/USER-GUIDE.en.md'];

test('both user guides are linked, cross-referenced and suitable as offline Markdown fixtures', () => {
  for (const readme of ['README.md', 'README.pt-BR.md']) {
    for (const guide of guides) assert.ok(read(readme).includes(`](${guide})`));
  }
  for (const [i, guide] of guides.entries()) {
    const content = read(guide);
    assert.ok(Buffer.byteLength(content, 'utf8') <= 2 * 1024 * 1024);
    assert.ok(!content.includes('\0'));
    assert.ok(content.includes(`](${guides[1-i].split('/').at(-1)})`));
    assert.doesNotMatch(content, /!\[|<\s*(?:img|script|iframe|object|embed|svg|form)\b|\]\(https?:/i);
    for (const match of content.matchAll(/\[[^\]\n]+\]\(([^)\s]+\.md)\)/g)) {
      assert.ok(existsSync(new URL(match[1], new URL(guide, root))), `${guide}: ${match[1]}`);
    }
    assert.match(content, /```rust\n/);
    assert.match(content, /<details>\n<summary>/);
    assert.match(content, /> \[!TIP\]/);
    assert.match(content, /^- \[x\]/m);
    const headings = new Set([...content.matchAll(/^#{1,6} (.+)$/gm)].map(m => m[1].trim().toLowerCase().replace(/\s/g, '-').replace(/[^\p{L}\p{N}_-]/gu, '')));
    for (const match of content.matchAll(/\]\(#([^)]*)\)/g)) assert.ok(headings.has(match[1]), `${guide}: ${match[1]}`);
  }
});

test('both user guides describe existing interface labels and configured limits', () => {
  const html = read('src/index.html');
  const menu = read('src-tauri/src/native_open.rs');
  const document = read('src-tauri/src/document.rs');
  const session = read('src-tauri/src/session.rs');
  assert.match(html, /min="80" max="160" step="10"/);
  assert.match(document, /MAX_DOCUMENT_BYTES: usize = 2 \* 1024 \* 1024/);
  assert.match(document, /MAX_RENDERED_BYTES: usize = 16 \* 1024 \* 1024/);
  assert.match(session, /MAX_OPEN_DOCUMENTS: usize = 64/);
  assert.match(session, /MAX_SESSION_BYTES: usize = 64 \* 1024 \* 1024/);
  for (const guide of guides) {
    const content = read(guide);
    for (const label of ['Abrir', 'Pesquisar', 'Documentos', 'Arkh Dark', 'Arkh Light', 'Charm Dark', 'Charm Light', 'Manter documentos recentes', 'Recarregar automaticamente', 'Restaurar documentos ao iniciar', 'Salvar perfil gráfico']) {
      assert.ok(html.includes(label), `UI: ${label}`);
      assert.ok(content.includes(label), `${guide}: ${label}`);
    }
    for (const key of ['O', 'F', '0']) {
      assert.ok(menu.includes(`CmdOrCtrl+${key}`));
      assert.ok(content.includes(`Ctrl+${key}`));
      assert.ok(content.includes(`Cmd+${key}`));
    }
    for (const limit of ['80%', '160%', '100%', '2 MiB', '16 MiB', '64 MiB']) assert.ok(content.includes(limit), `${guide}: ${limit}`);
    assert.ok(content.includes('ARKHMD_GRAPHICS_OVERRIDE=dmabuf ./src-tauri/target/release/arkhmd'));
  }
});
