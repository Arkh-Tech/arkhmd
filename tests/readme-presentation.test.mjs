import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, existsSync } from 'node:fs';

const root = new URL('../', import.meta.url);
const read = path => readFileSync(new URL(path, root), 'utf8');
const readmes = ['README.md', 'README.pt-BR.md'];

test('product READMEs use existing local media and documentation without external image services', () => {
  for (const name of readmes) {
    const text = read(name);
    const links = [...text.matchAll(/\]\(([^)\s]+)\)/g)].map(m => m[1]);
    const imageLinks = [...text.matchAll(/!\[[^\]]*\]\(([^)\s]+)\)|<img\s+[^>]*src="([^"]+)"/g)].map(m => m[1] ?? m[2]);
    assert.equal(imageLinks.length, 6);
    for (const link of imageLinks) assert.doesNotMatch(link, /^(?:[a-z]+:|\/)/i);
    for (const link of [...links, ...imageLinks]) {
      if (!link.startsWith('https://')) assert.ok(existsSync(new URL(link, root)), `${name}: ${link}`);
    }
    for (const doc of ['docs/USER-GUIDE.en.md', 'docs/USER-GUIDE.pt-BR.md', 'docs/ARCHITECTURE.md', 'docs/IPC.md', 'docs/QUALIFICATION.md', 'CHANGELOG.md', 'ROADMAP.md', 'LICENSE', 'NOTICE', 'THIRD_PARTY_LICENSES.md', `docs/history/${name}`, 'docs/media/README.md']) assert.ok(links.includes(doc), `${name}: ${doc}`);
    assert.match(text, /npm ci/);
    assert.doesNotMatch(text, /cargo generate-lockfile|npm install|cargo update/);
    assert.match(text, /08\.5/);
    assert.match(text, /(?:pending|pendente)/i);
  }
  const png = readFileSync(new URL('docs/media/screenshots/arkh-dark-08.5.png', root));
  assert.equal(png.subarray(0, 8).toString('hex'), '89504e470d0a1a0a');
  assert.equal(png.readUInt32BE(16), 1083);
  assert.equal(png.readUInt32BE(20), 668);
  assert.match(read('docs/media/README.md'), /image\(20261207-160755\)\.webp/);
});

test('presentation badges and theme palette track manifest and UI values', () => {
  const pkg = JSON.parse(read('package.json'));
  const cargo = read('src-tauri/Cargo.toml');
  const config = JSON.parse(read('src-tauri/tauri.conf.json'));
  const values = {
    version: pkg.version,
    rust: `edition ${cargo.match(/^edition = "(\d+)"/m)[1]}`,
    tauri: cargo.match(/^tauri = \{ version = "=([\d.]+)"/m)[1],
    license: cargo.match(/^license = "([^"]+)"/m)[1],
  };
  assert.equal(config.version, pkg.version);
  assert.equal(config.bundle.active, false);
  for (const [badge, value] of Object.entries(values)) {
    const svg = read(`docs/media/badges/${badge}.svg`);
    assert.ok(svg.includes(`>${value}</text>`), badge);
    assert.doesNotMatch(svg, /<script|<image|<foreignObject|\bhref=/i);
  }
  const themeCss = ['arkh-dark', 'arkh-light', 'charm-dark', 'charm-light'].map(id => [id, read(`src/themes/${id}.css`)]);
  const hex = val => (val.length === 4 ? '#' + [...val.slice(1)].map(c => c + c).join('') : val).toUpperCase();
  for (const name of readmes) {
    const text = read(name);
    for (const [id, css] of themeCss) {
      const label = id.split('-').map(s => s[0].toUpperCase() + s.slice(1)).join(' ');
      const row = text.split('\n').find(line => line.startsWith(`| ${label}`));
      assert.ok(row, `${name}: ${label}`);
      for (const prop of ['bg', 'accent']) assert.ok(row.includes(hex(css.match(new RegExp(`--${prop}:(#[a-fA-F0-9]+)`))[1])), `${name}: ${label} ${prop}`);
    }
  }
});
