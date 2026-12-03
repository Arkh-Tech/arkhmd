import { test } from 'node:test';
import assert from 'node:assert/strict';
import { decodeMarkdown, MAX_DOCUMENT_BYTES, readMarkdown, validateFile } from '../dist/components/files.js';

const bytes = (...values) => Uint8Array.from(values).buffer;

test('accepts Markdown names without relying on MIME or paths', () => {
  for (const name of ['README.md', 'Manual.MARKDOWN', 'ação.Md']) {
    assert.doesNotThrow(() => validateFile(name, 0));
  }
  for (const name of ['.md', 'a.txt', '../a.md', 'a\\b.md', 'a\n.md', 'a.md.exe', 'a\0.md']) {
    assert.throws(() => validateFile(name, 0), /Selecione/);
  }
});

test('validates byte limits before reading', async () => {
  assert.doesNotThrow(() => validateFile('a.md', MAX_DOCUMENT_BYTES));
  assert.throws(() => validateFile('a.md', MAX_DOCUMENT_BYTES + 1), /limite/);
  let called = false;
  await assert.rejects(readMarkdown({ name: 'a.md', size: MAX_DOCUMENT_BYTES + 1, arrayBuffer() { called = true; } }), /limite/);
  assert.equal(called, false);
});

test('decodes strict UTF-8 with optional BOM, empty files and Unicode', () => {
  assert.equal(decodeMarkdown(bytes(0xef, 0xbb, 0xbf, 0x61)), 'a');
  assert.equal(decodeMarkdown(new TextEncoder().encode('Olá 🌱').buffer), 'Olá 🌱');
  assert.equal(decodeMarkdown(bytes()), '');
  assert.throws(() => decodeMarkdown(bytes(0xff, 0xfe, 0x61, 0)), /UTF-8/);
  assert.throws(() => decodeMarkdown(bytes(0xc3, 0x28)), /UTF-8/);
  assert.throws(() => decodeMarkdown(bytes(0x61, 0, 0x62)), /binários/);
  assert.throws(() => decodeMarkdown(new ArrayBuffer(MAX_DOCUMENT_BYTES + 1)), /limite/);
});

test('reads only the explicitly selected file bytes', async () => {
  const file = new File(['# Documento\n**Olá**'], 'manual.MD', { type: 'application/octet-stream' });
  assert.equal(await readMarkdown(file), '# Documento\n**Olá**');
  await assert.rejects(readMarkdown(new File(['# Documento'], 'manual.exe')), /Selecione/);
});
