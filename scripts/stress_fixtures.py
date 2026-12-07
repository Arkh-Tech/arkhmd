#!/usr/bin/env python3
"""Generate bounded offline fixtures for explicit ArkhMD stress testing."""
import argparse
import json
from pathlib import Path
import sys

MAX_DOCUMENT_BYTES = 2 * 1024 * 1024


def fixtures():
    prefix = b'# Exact boundary\n\n```text\n'
    suffix = b'\nEND_BOUNDARY\n```\n'
    exact = prefix + b'x' * (MAX_DOCUMENT_BYTES - len(prefix) - len(suffix)) + suffix
    yield 'boundary-2m.md', exact, 'open'
    yield 'over-limit.md', exact + b'\n', 'reject'
    yield 'invalid-utf8.md', b'# Invalid encoding\n\n\xff\xfe\n', 'reject'
    yield 'nul.md', b'# Binary marker\n\ntext\x00end\n', 'reject'
    yield 'wrong-extension.txt', b'# Wrong extension\n', 'reject'
    yield 'bom.md', b'\xef\xbb\xbf# UTF-8 BOM\n\nEND_BOM\n', 'open'
    yield 'headings.md', ('## Repeated\n\nText.\n\n' * 4096 + 'END_HEADINGS\n').encode(), 'open'
    table = '# Table\n\n| A | B | C |\n|---|---|---|\n'
    table += ''.join(f'| {i} | text | value |\n' for i in range(2000))
    yield 'table.md', (table + '\nEND_TABLE\n').encode(), 'open'
    nested = '# Nested list\n\n' + ''.join('  ' * i + '- Item\n' for i in range(24))
    yield 'nested.md', (nested + '\nEND_NESTED\n').encode(), 'open'
    code = '# Code fallback\n\n```rust\n' + 'x' * 17000 + '\nEND_LARGE_CODE\n```\n\n'
    code += '```rust\nlet value = 42;\n```\n\n' * 80
    code += '```text\ncopy example\n```\n\n' * 1020
    yield 'code-limits.md', (code + 'END_CODE\n').encode(), 'open'
    yield 'search-limits.md', ('# Search\n\n' + 'needle ' * 1500 + '\n\nEND_SEARCH\n').encode(), 'open'
    for i in range(1, 66):
        yield f'session-{i:02d}.md', f'# Session {i:02d}\n\nDocument {i:02d}.\n'.encode(), 'session'


def generate(directory):
    # No overwrite or recursive deletion, including an existing symlink.
    directory.mkdir()
    report = {}
    for name, raw, expected in fixtures():
        with (directory / name).open('xb') as target:
            target.write(raw)
        report[name] = {'bytes': len(raw), 'expected': expected}
    return {'schema': 1, 'kind': 'stress-fixtures', 'files': report}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('directory', type=Path, help='New directory; must not exist')
    args = parser.parse_args()
    try:
        report = generate(args.directory)
    except OSError as error:
        print(f'Fixture generation failed ({type(error).__name__}); use a new directory.', file=sys.stderr)
        return 1
    print(json.dumps(report, indent=2))
    return 0


if __name__ == '__main__':
    sys.exit(main())
