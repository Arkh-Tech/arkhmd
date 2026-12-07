#!/usr/bin/env python3
"""Launch a local ArkhMD process with an explicit Linux graphics profile."""
import argparse
import os
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parent.parent
MODES = ('system', 'dmabuf', 'compositing')
DMABUF = 'WEBKIT_DISABLE_DMABUF_RENDERER'
COMPOSITING = 'WEBKIT_DISABLE_COMPOSITING_MODE'


def environment_overrides(mode):
    """Return (variable to unset, variable to set), or no override."""
    if mode == 'system':
        return ()
    if mode == 'dmabuf':
        return COMPOSITING, DMABUF
    if mode == 'compositing':
        return DMABUF, COMPOSITING
    raise ValueError('Modo gráfico desconhecido.')


def desktop_prefix(mode):
    overrides = environment_overrides(mode)
    if not overrides:
        return ''
    unset, enable = overrides
    return f'env -u {unset} {enable}=1 '


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--graphics-mode', choices=MODES, default='system')
    parser.add_argument('--binary', type=Path, default=ROOT / 'src-tauri/target/release/arkhmd')
    parser.add_argument('document', nargs='?', help='Um arquivo Markdown local (opcional).')
    args = parser.parse_args()
    if not sys.platform.startswith('linux'):
        parser.error('Perfis gráficos disponíveis somente no Linux.')
    try:
        binary = args.binary.resolve(strict=True)
        if not binary.is_file() or not os.access(binary, os.X_OK):
            raise ValueError('Compile o executável antes de iniciar o ArkhMD.')
        env = os.environ.copy()
        overrides = environment_overrides(args.graphics_mode)
        if overrides:
            unset, enable = overrides
            env.pop(unset, None)
            env[enable] = '1'
        argv = [str(binary)]
        if args.document is not None:
            argv.extend(['--', args.document])
        # Replace this launcher; do not use a shell or modify the parent environment.
        os.execve(binary, argv, env)
    except (OSError, ValueError) as exc:
        parser.exit(1, f'Erro: {exc}\n')


if __name__ == '__main__':
    main()
