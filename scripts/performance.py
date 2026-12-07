#!/usr/bin/env python3
"""Opt-in, local Linux diagnostics. No document content or paths in reports."""
import argparse
import json
import os
from pathlib import Path
import statistics
import subprocess
import sys
import time

PROC = Path('/proc')
ROOT = Path(__file__).resolve().parent.parent


def parse_stat(raw):
    # comm is parenthesized and may contain spaces and closing parentheses.
    pid = int(raw.split(' ', 1)[0])
    fields = raw[raw.rfind(')') + 2:].split()
    return pid, int(fields[1]), int(fields[19]), int(fields[11]) + int(fields[12])


def process_table(proc):
    result = {}
    for entry in proc.iterdir():
        if not entry.name.isdecimal():
            continue
        try:
            pid, parent, start, ticks = parse_stat((entry / 'stat').read_text())
            result[pid] = (parent, start, ticks)
        except (OSError, ValueError, IndexError):
            continue
    return result


def descendants(table, root):
    children = {root}
    while True:
        next_children = children | {pid for pid, row in table.items() if row[0] in children}
        if next_children == children:
            return children & table.keys()
        children = next_children


def read_kib(path, key):
    try:
        for line in path.read_text().splitlines():
            if line.startswith(key + ':'):
                fields = line.split()
                if len(fields) == 3 and fields[2] == 'kB':
                    return int(fields[1])
    except (OSError, ValueError):
        pass
    return None


def snapshot(proc, root, start):
    table = process_table(proc)
    if root not in table or table[root][1] != start:
        return None
    rows = {}
    for pid in descendants(table, root):
        _, identity, ticks = table[pid]
        rss = read_kib(proc / str(pid) / 'status', 'VmRSS')
        pss = read_kib(proc / str(pid) / 'smaps_rollup', 'Pss')
        # Avoid attributing memory to a reused PID after the table scan.
        try:
            _, _, current_start, _ = parse_stat((proc / str(pid) / 'stat').read_text())
        except (OSError, ValueError, IndexError):
            continue
        if current_start == identity:
            rows[(pid, identity)] = (ticks, rss, pss)
    return rows if (root, start) in rows else None


def sum_known(rows, index):
    values = [row[index] for row in rows.values()]
    return sum(values) if values and all(v is not None for v in values) else None


def interval(previous, current, seconds, hz):
    common = previous.keys() & current.keys()
    delta = sum(max(0, current[key][0] - previous[key][0]) for key in common)
    return {
        'processes': len(current),
        'rss_kib_sum': sum_known(current, 1),
        'pss_kib_sum': sum_known(current, 2),
        'cpu_percent_one_core': round(100 * delta / hz / seconds, 3),
        'process_set_changed': previous.keys() != current.keys(),
    }


def summarize(samples, key):
    values = [row[key] for row in samples if row[key] is not None]
    return {'median': statistics.median(values), 'max': max(values), 'n': len(values)} if values else None


def sample(args):
    root = args.pid
    if root <= 0 or Path(os.readlink(PROC / str(root) / 'exe')).name != 'arkhmd':
        raise ValueError('Informe o PID principal de um binário arkhmd em execução.')
    table = process_table(PROC)
    start = table[root][1]
    previous = snapshot(PROC, root, start)
    if previous is None:
        raise ValueError('Processo encerrado antes da amostragem.')
    hz = os.sysconf('SC_CLK_TCK')
    samples = []
    previous_time = began = time.monotonic()
    while previous_time - began < args.seconds:
        time.sleep(min(args.interval, args.seconds - (previous_time - began)))
        current = snapshot(PROC, root, start)
        now = time.monotonic()
        if current is None:
            break
        row = interval(previous, current, now - previous_time, hz)
        row['elapsed_s'] = round(now - began, 3)
        samples.append(row)
        previous, previous_time = current, now
    if not samples:
        raise ValueError('Nenhuma amostra completa; mantenha o aplicativo aberto.')
    stable = [row for row in samples if not row['process_set_changed']]
    return {
        'schema': 1, 'kind': 'process-tree', 'label': args.label,
        'requested_seconds': args.seconds, 'observed_seconds': samples[-1]['elapsed_s'],
        'rss_kib_sum': summarize(samples, 'rss_kib_sum'),
        'pss_kib_sum': summarize(samples, 'pss_kib_sum'),
        'cpu_percent_one_core_stable_tree': summarize(stable, 'cpu_percent_one_core'),
        'samples': samples,
    }


def startup(args):
    binary = args.binary.resolve(strict=True)
    if binary.name != 'arkhmd' or not binary.is_file() or not os.access(binary, os.X_OK):
        raise ValueError('Use um executável arkhmd válido.')
    if not sys.stdin.isatty():
        raise ValueError('A medição de startup exige um terminal interativo.')
    # Detect existing visible instances for this user; single-instance can
    # otherwise forward the launch. This is a best-effort check, not a lock.
    for pid in process_table(PROC):
        try:
            if Path(os.readlink(PROC / str(pid) / 'exe')).name == 'arkhmd':
                raise ValueError('Feche todas as instâncias do ArkhMD antes de medir.')
        except OSError:
            continue
    env = {**os.environ, 'ARKHMD_GRAPHICS_OVERRIDE': args.graphics_mode}
    command = [str(binary)]
    if args.document is not None:
        document = args.document.resolve(strict=True)
        command.extend(['--', str(document)])
    print('Pressione Enter quando o conteúdo estiver visível e utilizável. Depois feche o ArkhMD normalmente.', file=sys.stderr)
    began = time.monotonic()
    process = subprocess.Popen(command, env=env, stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL)
    input()
    elapsed = time.monotonic() - began
    if process.poll() is not None:
        raise ValueError('O processo saiu antes da confirmação; medição descartada.')
    print(f'PID para amostragem em outro terminal: {process.pid}', file=sys.stderr)
    return {'schema': 1, 'kind': 'manual-startup', 'graphics_mode': args.graphics_mode,
            'document_argument': args.document is not None, 'ready_seconds_manual': round(elapsed, 3)}


def fixtures(args):
    # New directory only; never overwrite documents. ASCII fixtures are
    # deterministic, contain no external links or images, and stay below 2 MiB.
    args.directory.mkdir(mode=0o700)
    paragraph = '## Section\n\nArkhMD **baseline** text with `code`.\n\n- First\n- Second\n\n| A | B |\n|---|---|\n| 1 | 2 |\n\n'
    code = 'fn main() {\n    let message = "ArkhMD";\n    println!("{}", message);\n}\n'
    sources = {f'prose-{size}k.md': paragraph * (size * 1024 // len(paragraph)) for size in (16, 256, 1024)}
    sources.update({f'code-{lang}.md': (f'```{lang}\n{code}```\n\n') * 12 for lang in ('text', 'rust')})
    sources['many-blocks.md'] = ('```rust\n' + code + '```\n\n') * 300
    for name, text in sources.items():
        with (args.directory / name).open('x', encoding='utf-8', newline='\n') as stream:
            stream.write(text)
    return {'schema': 1, 'kind': 'fixtures', 'files': {name: len(text.encode()) for name, text in sources.items()}}


def bounded_int(low, high):
    def parse(value):
        number = int(value)
        if not low <= number <= high:
            raise argparse.ArgumentTypeError(f'Use um inteiro entre {low} e {high}.')
        return number
    return parse


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    subs = parser.add_subparsers(dest='command', required=True)
    samples = subs.add_parser('sample', help='Amostragem da árvore de processos Linux')
    samples.add_argument('--pid', required=True, type=int)
    samples.add_argument('--seconds', type=bounded_int(2, 600), default=30)
    samples.add_argument('--interval', type=bounded_int(1, 10), default=1)
    samples.add_argument('--label', choices=('welcome', 'prose', 'code', 'many-blocks', 'multiple', 'reload', 'session', 'closed-documents'), required=True)
    samples.set_defaults(action=sample)
    launch = subs.add_parser('startup', help='Inicialização com confirmação manual')
    launch.add_argument('--binary', type=Path, default=ROOT / 'src-tauri/target/release/arkhmd')
    launch.add_argument('--graphics-mode', choices=('system', 'dmabuf', 'compositing'), default='dmabuf')
    launch.add_argument('--document', type=Path)
    launch.set_defaults(action=startup)
    generate = subs.add_parser('fixtures', help='Gerar documentos sintéticos em pasta nova')
    generate.add_argument('directory', type=Path)
    generate.set_defaults(action=fixtures)
    args = parser.parse_args()
    if args.command != 'fixtures' and not sys.platform.startswith('linux'):
        parser.error('Este diagnóstico de processos requer Linux.')
    try:
        result = args.action(args)
    except KeyboardInterrupt:
        print("Diagnóstico cancelado; feche o aplicativo manualmente se estiver aberto.", file=sys.stderr)
        return 130
    except (OSError, ValueError, KeyError, EOFError) as exc:
        # Do not echo OS errors that may contain private paths.
        print(f'Diagnóstico interrompido ({type(exc).__name__}).', file=sys.stderr)
        if isinstance(exc, ValueError):
            print(str(exc), file=sys.stderr)
        return 1
    print(json.dumps(result, ensure_ascii=False, indent=2, allow_nan=False))
    return 0


if __name__ == '__main__':
    sys.exit(main())
