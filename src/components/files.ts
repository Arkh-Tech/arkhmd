export const MAX_DOCUMENT_BYTES = 2 * 1024 * 1024;

export function validateFile(name: string, size: number): void {
  if (!/^.+\.(md|markdown)$/i.test(name) || /[\\/\u0000-\u001f\u007f-\u009f]/u.test(name) || new TextEncoder().encode(name).length > 1024) {
    throw new Error('Selecione um arquivo .md ou .markdown válido.');
  }
  if (!Number.isSafeInteger(size) || size < 0 || size > MAX_DOCUMENT_BYTES) {
    throw new Error('O documento excede o limite de 2 MiB.');
  }
}

export function decodeMarkdown(bytes: ArrayBuffer): string {
  if (bytes.byteLength > MAX_DOCUMENT_BYTES) throw new Error('O documento excede o limite de 2 MiB.');
  let markdown: string;
  try {
    markdown = new TextDecoder('utf-8', { fatal: true }).decode(bytes);
  } catch {
    throw new Error('Codificação inválida. Abra um documento UTF-8.');
  }
  if (markdown.includes('\0')) throw new Error('O documento contém dados binários inválidos.');
  return markdown;
}

export async function readMarkdown(file: File): Promise<string> {
  validateFile(file.name, file.size);
  return decodeMarkdown(await file.arrayBuffer());
}
