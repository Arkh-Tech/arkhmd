#!/usr/bin/env python3
"""Register a locally built ArkhMD in the Linux user's application menu."""
import argparse
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

from linux_graphics import MODES, desktop_prefix

ROOT = Path(__file__).resolve().parent.parent
DESKTOP_ID = 'br.com.arkhtech.arkhmd.desktop'
WAYLAND_COMPAT_ID = 'arkhmd.desktop'


def desktop_path(path):
    """Accept ordinary UTF-8 paths, including spaces, without Exec ambiguities."""
    text = str(path)
    text.encode('utf-8')  # Reject undecodable filesystem names.
    if any(ord(c) < 32 or ord(c) == 127 or c in '\\"`$%' for c in text):
        raise ValueError('Caminho incompatível com o registro desktop de desenvolvimento.')
    return text


def register(binary, wayland_compat=False, graphics_mode="system", update_graphics_mode=False):
    binary = binary.resolve(strict=True)
    if not binary.is_file() or not os.access(binary, os.X_OK):
        raise ValueError('Compile o executável release antes de registrar o ArkhMD.')
    icon = (ROOT / 'src-tauri/icons/128x128.png').resolve(strict=True)
    if not icon.is_file():
        raise ValueError('Ícone do aplicativo indisponível.')
    # %f is expanded by the desktop environment as a single local filename.
    # No shell or URL handler, and no modification to mimeapps.list.
    def make_entry(mode):
        return '\n'.join([
            '[Desktop Entry]', 'Type=Application', 'Name=ArkhMD',
            'Comment=Read-only Markdown viewer',
            'Comment[pt_BR]=Visualizador Markdown somente leitura',
            f'Exec={desktop_prefix(mode)}"{desktop_path(binary)}" %f', f'Icon={desktop_path(icon)}',
            'Terminal=false', 'Categories=Utility;',
            'MimeType=text/markdown;', '',
        ])
    data_home = Path(os.environ.get('XDG_DATA_HOME', ''))
    if not data_home.is_absolute():
        data_home = Path.home() / '.local/share'
    applications = data_home / 'applications'
    applications.mkdir(parents=True, exist_ok=True)
    def alias_entry(mode):
        return make_entry(mode).replace(
            'MimeType=text/markdown;\n', 'NoDisplay=true\nStartupWMClass=arkhmd\n', 1)

    entries = {applications / DESKTOP_ID: (make_entry(graphics_mode), make_entry)}
    alias = applications / WAYLAND_COMPAT_ID
    # An existing alias must not keep launching with the old profile.
    if wayland_compat or (update_graphics_mode and (alias.exists() or alias.is_symlink())):
        # KWin may report the binary basename instead of the GTK application ID.
        # Keep the original launcher/association; the alias is not a second menu item.
        data_dirs = os.environ.get('XDG_DATA_DIRS') or '/usr/local/share:/usr/share'
        for directory in data_dirs.split(':'):
            if Path(directory).is_absolute():
                system_entry = Path(directory) / 'applications' / WAYLAND_COMPAT_ID
                if system_entry.exists() or system_entry.is_symlink():
                    raise ValueError(f'Registro de compatibilidade já existe: {system_entry}. Revise-o manualmente.')
        entries[alias] = (alias_entry(graphics_mode), alias_entry)
    # Preflight all destinations, including the alias, before changing anything.
    changes = []
    for destination, (content, template) in entries.items():
        previous = None
        if destination.exists() or destination.is_symlink():
            if destination.is_symlink() or not destination.is_file():
                raise ValueError(f'Registro incompatível: {destination}. Revise-o manualmente.')
            previous = destination.read_bytes()
            if previous == content.encode('utf-8'):
                continue
            if not update_graphics_mode or previous not in {
                template(mode).encode('utf-8') for mode in MODES
            }:
                raise ValueError(f'Já existe um registro diferente: {destination}. Revise-o manualmente.')
        changes.append((destination, content, previous))
    # Validate every candidate before publishing. Replace only known generated entries.
    with tempfile.TemporaryDirectory(prefix='.arkhmd-', dir=applications) as tmp:
        validator = shutil.which('desktop-file-validate')
        for destination, content, _ in changes:
            candidate = Path(tmp) / destination.name
            candidate.write_text(content, encoding='utf-8')
            candidate.chmod(0o644)
            if validator:
                subprocess.run([validator, str(candidate)], check=True)
        # Recheck all targets before publication; no global transaction across both files.
        for destination, _, previous in changes:
            if previous is None:
                if destination.exists() or destination.is_symlink():
                    raise ValueError(f'Registro criado durante a operação: {destination}.')
            elif (destination.is_symlink() or not destination.is_file()
                  or destination.read_bytes() != previous):
                raise ValueError(f'Registro alterado durante a operação: {destination}.')
        for destination, _, previous in changes:
            candidate = Path(tmp) / destination.name
            if previous is None:
                os.link(candidate, destination)
            else:
                os.replace(candidate, destination)
    cache = shutil.which('update-desktop-database')
    if cache:
        if subprocess.run([cache, str(applications)], check=False).returncode:
            print('Aviso: não foi possível atualizar o cache de aplicativos.', file=sys.stderr)
    for destination in entries:
        print(f'Registro disponível: {destination}')
    print(f'Modo gráfico: {graphics_mode}')
    print('Nenhum leitor padrão foi alterado. Selecione ArkhMD em Abrir com.')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--binary', type=Path, default=ROOT / 'src-tauri/target/release/arkhmd',
                        help='Executável release local (padrão: target/release/arkhmd).')
    parser.add_argument('--wayland-compat', action='store_true',
                        help='Criar também arkhmd.desktop oculto para janelas identificadas como arkhmd.')
    parser.add_argument('--graphics-mode', choices=MODES,
                        help='Perfil de renderização local (padrão: system).')
    parser.add_argument('--update-graphics-mode', action='store_true',
                        help='Atualizar somente registros ArkhMD reconhecidos, inclusive alias existente.')
    args = parser.parse_args()
    if args.update_graphics_mode and args.graphics_mode is None:
        parser.error('--update-graphics-mode exige --graphics-mode explícito.')
    if not sys.platform.startswith('linux'):
        parser.error('Registro disponível somente no Linux.')
    try:
        register(args.binary, args.wayland_compat, args.graphics_mode or 'system',
                 args.update_graphics_mode)
    except (OSError, ValueError, subprocess.CalledProcessError) as exc:
        parser.exit(1, f'Erro: {exc}\n')


if __name__ == '__main__':
    main()
