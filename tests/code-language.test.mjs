import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { codeLanguageLabel, installCodeCopy } from '../dist/components/code-copy.js';

const read = path => readFileSync(new URL(`../${path}`, import.meta.url), 'utf8');

test('language labels preserve canonical names and use a generic fallback', () => {
  for (const name of ['Rust', 'TypeScript', 'C++', 'C#', 'PowerShell', 'YAML']) {
    assert.equal(codeLanguageLabel(`language-${name}`), name);
  }
  assert.equal(codeLanguageLabel('language-PlainText'), 'Texto simples');
  for (const invalid of [null, '', 'language-', 'language-Rust arkhmd-code-actions', 'language-<img>', 'language-' + 'x'.repeat(33)]) {
    assert.equal(codeLanguageLabel(invalid), 'Código');
  }
});

test('language metadata adds only a trusted header and does not change the code text', () => {
  const element = tag => ({
    tag, children: [], className: '', textContent: '',
    classList: { contains: () => false },
    setAttribute() {}, addEventListener() {}, removeEventListener() {}, remove() {},
    append(...children) { this.children.push(...children); },
    before(wrapper) { this.wrapper = wrapper; },
  });
  const code = element('code');
  const pre = element('pre');
  code.parentElement = pre;
  code.textContent = '  let ação = "<&>";\n';
  code.getAttribute = name => name === 'class' ? 'language-Rust' : null;
  const reader = {
    getElementById: () => ({ querySelectorAll: () => [code] }),
    createElement: element, addEventListener() {}, removeEventListener() {},
  };
  const surface = element('surface');
  const host = { createElement: element, addEventListener() {}, removeEventListener() {},
    defaultView: { requestAnimationFrame: () => 1, cancelAnimationFrame() {}, setInterval: () => 2, clearInterval() {},
      addEventListener() {}, removeEventListener() {} } };
  const dispose = installCodeCopy({ contentDocument: reader, parentElement: surface }, host, () => true);
  const [header, block] = pre.wrapper.children;
  assert.equal(block, pre);
  assert.equal(header.className, 'arkhmd-code-actions');
  assert.equal(header.children[0].className, 'arkhmd-code-language');
  assert.equal(header.children[0].textContent, 'Rust');
  assert.equal(header.children[1].className, 'arkhmd-code-copy-slot');
  assert.equal(header.children.length, 2);
  assert.equal(surface.children[0].children[1].textContent, 'Copiar');
  assert.equal(surface.children[0].children[1].tag, 'button');
  assert.equal(code.textContent, '  let ação = "<&>";\n');
  dispose();
});

test('sanitizer accepts only canonicalized language classes and search excludes the header', () => {
  const security = read('src-tauri/src/renderer/security.rs');
  assert.match(security, /"class" if tag == "code" => value\s*\.strip_prefix\("language-"\)\s*\.and_then\(super::highlight::language_class\)/);
  assert.match(read('src/components/search.ts'), /section\.external-links, \.arkhmd-code-actions/);
  assert.match(read('src/viewer.css'), /\.arkhmd-code-language \{[^}]*margin-inline-end: auto/);
  assert.match(read('src/viewer.html'), /script-src 'none'/);
});
