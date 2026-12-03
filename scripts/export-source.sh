#!/usr/bin/env bash
# ArkhMD - exportação de fontes para continuidade do desenvolvimento.
set -euo pipefail

if (( $# > 1 )); then
  echo "Uso: bash $0 [diretorio-do-arkhmd]" >&2
  exit 2
fi

if (( $# == 1 )); then
  root="$1"
elif [[ -f package.json && -f src-tauri/Cargo.toml ]]; then
  root="$PWD"
else
  root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
fi

command -v python3 >/dev/null || { echo 'Python 3 é necessário.' >&2; exit 1; }
python3 - "$root" <<'PY'
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import zipfile

root = Path(sys.argv[1]).resolve()
required = (
    'package.json', 'package-lock.json', 'src-tauri/Cargo.toml',
    'src-tauri/Cargo.lock', 'src-tauri/tauri.conf.json',
    'src/index.html', 'AGENTS.md', 'ROADMAP.md', 'CHANGELOG.md',
)
missing = [p for p in required if not (root / p).is_file()]
if missing:
    sys.exit('Exportação interrompida. Arquivos obrigatórios ausentes:\n  ' + '\n  '.join(missing))
try:
    package = json.loads((root / 'package.json').read_text(encoding='utf-8'))
except (OSError, ValueError) as exc:
    sys.exit(f'package.json inválido: {exc}')
if package.get('name') != 'arkhmd':
    sys.exit('Este diretório não parece ser o projeto ArkhMD.')

# Lista positiva: somente fontes, documentação e configurações conhecidas.
root_files = {
    '.gitignore', '.gitattributes', '.editorconfig', 'AGENTS.md', 'CHANGELOG.md',
    'README.md', 'README.pt-BR.md', 'ROADMAP.md', 'LICENSE', 'NOTICE',
    'CONTRIBUTING.md', 'SECURITY.md', 'CODE_OF_CONDUCT.md', 'THIRD_PARTY_LICENSES.md',
    'package.json', 'package-lock.json', 'tsconfig.json', 'rust-toolchain.toml',
    'rust-toolchain', 'rustfmt.toml', '.rustfmt.toml', 'export-source.sh',
}
source_dirs = ('src', 'src-tauri', 'scripts', 'tests', 'docs', '.github')
excluded_dirs = {
    '.git', 'node_modules', 'target', 'dist', 'gen', 'coverage', '.cache',
    '__pycache__', '.idea', '.vscode', 'backups', 'secrets', 'credentials',
    'logs', 'tmp', 'temp', 'private', '.ssh', '.gnupg',
}
excluded_names = {
    '.npmrc', 'credentials.json', 'secrets.json', 'id_rsa', 'id_ed25519',
    'config.local.json', '.ds_store', 'thumbs.db',
}
excluded_suffixes = {
    '.zip', '.tar', '.gz', '.7z', '.rar', '.patch', '.diff', '.log', '.bak',
    '.tmp', '.swp', '.pem', '.key', '.p12', '.pfx', '.jks', '.keystore',
    '.exe', '.msi', '.deb', '.rpm', '.appimage', '.dmg', '.so', '.dll', '.dylib',
}

in_git = False
try:
    result = subprocess.run(['git', '-C', str(root), 'rev-parse', '--show-toplevel'],
                            capture_output=True, text=True, check=False)
    in_git = result.returncode == 0 and Path(result.stdout.strip()).resolve() == root
except FileNotFoundError:
    pass


def excluded(path):
    parts = [p.lower() for p in path.parts]
    name = parts[-1]
    return (any(p in excluded_dirs for p in parts[:-1])
            or name in excluded_names
            or name == '.env' or name.startswith('.env.')
            or name.endswith('.local') or '.local.' in name
            or name.endswith('~') or path.suffix.lower() in excluded_suffixes)


files = set()
for name in root_files:
    p = root / name
    if p.is_file() and not p.is_symlink():
        files.add(Path(name))
for name in source_dirs:
    directory = root / name
    if directory.is_symlink() or not directory.is_dir():
        continue
    for current, dirs, names in os.walk(directory, followlinks=False):
        current = Path(current)
        dirs[:] = sorted(d for d in dirs if d.lower() not in excluded_dirs
                         and not (current / d).is_symlink())
        for name in names:
            p = current / name
            rel = p.relative_to(root)
            if p.is_file() and not p.is_symlink() and not excluded(rel):
                files.add(rel)

# Respeitar também as regras de ignore locais; arquivos rastreados são
# mantidos, salvo exclusões explícitas acima. Lockfiles são obrigatórios.
if in_git and files:
    candidates = sorted(files)
    result = subprocess.run(['git', '-C', str(root), 'check-ignore', '-z', '--stdin'],
                            input=b''.join(os.fsencode(p) + b'\0' for p in candidates),
                            stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    if result.returncode not in (0, 1):
        sys.exit('Falha ao consultar regras Git ignore; exportação cancelada.')
    ignored = {Path(os.fsdecode(p)) for p in result.stdout.split(b'\0') if p}
    files.difference_update(ignored - {Path(p) for p in required})

if not set(map(Path, required)).issubset(files):
    sys.exit('Arquivo obrigatório excluído ou link simbólico; revise a árvore de fontes.')

output = root / 'arkhmd-source.zip'
if output.exists() or output.is_symlink():
    sys.exit(f'Já existe {output.name}. Renomeie ou remova o ZIP anterior antes de exportar.')
fd, temp_name = tempfile.mkstemp(prefix='.arkhmd-export-', suffix='.tmp', dir=root)
os.close(fd)
temp = Path(temp_name)
try:
    with zipfile.ZipFile(temp, 'w', zipfile.ZIP_DEFLATED, compresslevel=6) as archive:
        for rel in sorted(files):
            archive.write(root / rel, 'arkhmd/' + rel.as_posix())
    with zipfile.ZipFile(temp) as archive:
        if archive.testzip() is not None:
            sys.exit('Falha na verificação de integridade do ZIP.')
        if len(archive.namelist()) != len(files):
            sys.exit('Quantidade de arquivos divergente.')
    # Publicar sem substituir um ZIP que possa ter surgido durante a exportação.
    os.link(temp, output)
finally:
    temp.unlink(missing_ok=True)

print(f'\nExportação concluída: {output}')
print(f'Versão: {package.get("version", "não informada")} | Arquivos: {len(files)} | Bytes: {output.stat().st_size}')
print('SHA-256 Cargo.lock: ' + hashlib.sha256((root / 'src-tauri/Cargo.lock').read_bytes()).hexdigest())
print('SHA-256 package-lock.json: ' + hashlib.sha256((root / 'package-lock.json').read_bytes()).hexdigest())
print('\nRevise o conteúdo antes de compartilhar: python3 -m zipfile -l arkhmd-source.zip')
print('A exportação não é uma auditoria de segredos. Confira fontes e documentos.')
PY
