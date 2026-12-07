#!/usr/bin/env python3
"""Collect local license evidence; never approve a license or a release."""
import argparse
from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import tomllib

from dependency_inventory import ROOT, inventory

LEGAL_NAME = re.compile(r'^(?:licen[cs]es?|copying|copyright|notices?|third[-_ ]party|unlicense|authors|attributions?)(?:[._ -]|$)', re.I)
LEGAL_SUFFIX = re.compile(r'[-_](?:licen[cs]e|notice|copyright)(?:\.[^.]+)?$', re.I)
LEGAL_DIRS = {'licenses', 'licences', 'legal', 'license', 'licence'}
SKIP_DIRS = {'.git', 'node_modules', 'target', '__pycache__'}


def digest(data):
    return hashlib.sha256(data).hexdigest()


def key(package):
    return (package['name'], package['version'], package.get('source'))


def local_file(base, relative):
    """Only regular files within a package; no symlink components."""
    rel = Path(relative)
    if rel.is_absolute() or not rel.parts or '..' in rel.parts:
        return None
    path = base
    for part in rel.parts:
        path = path / part
        if path.is_symlink():
            return None
    return path if path.is_file() else None


def evidence(base, declared=None, readme=False):
    candidates = set()
    problems = []
    for directory, dirs, files in os.walk(base, followlinks=False, onerror=lambda _: problems.append('unreadable_directory')):
        folder = Path(directory)
        dirs[:] = sorted(d for d in dirs if d not in SKIP_DIRS and not (folder / d).is_symlink())
        for name in files:
            rel = (folder / name).relative_to(base)
            if LEGAL_NAME.match(name) or LEGAL_SUFFIX.search(name) or any(p.lower() in LEGAL_DIRS for p in rel.parts[:-1]):
                candidates.add(rel)
            elif readme and len(rel.parts) == 1 and name.lower().startswith('readme'):
                candidates.add(rel)
    if declared:
        candidates.add(Path(declared))
    results = []
    for rel in sorted(candidates):
        path = local_file(base, rel)
        if path is None:
            problems.append('unavailable_or_outside_package_evidence')
            continue
        results.append((rel, path.read_bytes()))
    return results, sorted(set(problems))


def save_evidence(output, prefix, files):
    entries = []
    for rel, data in files:
        dest = prefix / rel
        path = output / dest
        path.parent.mkdir(parents=True, exist_ok=True)
        with path.open('xb') as handle:
            handle.write(data)
        entries.append({'file': dest.as_posix(), 'sha256': digest(data), 'bytes': len(data)})
    return entries


def collect(root, output, metadata):
    report = inventory(root)
    locked = {key(p): p for p in report['rust']['packages']}
    actual = {}
    for p in metadata['packages']:
        ident = key(p)
        if ident not in locked:
            if ident == ('arkhmd', '0.1.0', None) and Path(p['manifest_path']).resolve() == (root / 'src-tauri/Cargo.toml').resolve():
                continue
            raise ValueError('Cargo metadata includes a package outside the locked set')
        if ident in actual:
            raise ValueError('Duplicate Cargo metadata package')
        actual[ident] = p
    rows = []
    for i, (ident, lock) in enumerate(sorted(locked.items(), key=lambda x: str(x[0]))):
        p = actual.get(ident)
        row = {k: lock.get(k) for k in ('name', 'version', 'source', 'checksum')}
        row.update(ecosystem='rust', license=None, evidence=[], issues=[])
        if p is None:
            row['issues'].append('missing_cargo_metadata')
        else:
            manifest = Path(p['manifest_path'])
            if not manifest.is_file() or manifest.is_symlink():
                row['issues'].append('missing_manifest')
            else:
                info = tomllib.loads(manifest.read_text(encoding='utf-8'))['package']
                if (info['name'], info['version']) != ident[:2]:
                    raise ValueError('Cargo package manifest identity mismatch')
                row['license'] = p.get('license')
                declared = p.get('license_file')
                if declared and Path(declared).is_absolute():
                    try:
                        declared = str(Path(declared).relative_to(manifest.parent))
                    except ValueError:
                        declared = '../outside-package'
                files, issues = evidence(manifest.parent, declared, readme=p['name'] == 'syntect')
                row['issues'].extend(issues)
                row['evidence'] = save_evidence(output, Path('rust') / f'{i:04d}', files)
                if not row['license'] and not declared:
                    row['issues'].append('missing_license_declaration')
        if not row['evidence']:
            row['issues'].append('no_candidate_files')
        elif all(Path(item['file']).name.lower().startswith('readme') for item in row['evidence']):
            row['issues'].append('only_readme_evidence')
        rows.append(row)
    npm_lock = json.loads((root / 'package-lock.json').read_text(encoding='utf-8'))['packages']
    for i, p in enumerate(report['npm']['packages']):
        rel = Path(p['path'])
        if rel.is_absolute() or '..' in rel.parts or rel.parts[0] != 'node_modules':
            raise ValueError('Invalid npm lock path')
        name = p['path'].split('node_modules/')[-1]
        row = {'ecosystem': 'npm', 'name': name, 'version': p['version'], 'license': p['license'],
               'dev': p['dev'], 'integrity': p['integrity'], 'evidence': [], 'issues': []}
        manifest = local_file(root, rel / 'package.json')
        if manifest is None:
            row['issues'].append('missing_installed_npm_package')
        else:
            info = json.loads(manifest.read_text(encoding='utf-8'))
            if info.get('name') != name or info.get('version') != p['version']:
                raise ValueError('Installed npm package identity mismatch')
            if info.get('license') != npm_lock[p['path']].get('license'):
                row['issues'].append('npm_license_metadata_mismatch')
            row['installed_license'] = info.get('license')
            files, issues = evidence(manifest.parent)
            row['issues'].extend(issues)
            row['evidence'] = save_evidence(output, Path('npm') / f'{i:04d}', files)
        if not row['license']:
            row['issues'].append('missing_license_declaration')
        if not row['evidence']:
            row['issues'].append('no_candidate_files')
        rows.append(row)
    if inventory(root)['lock_sha256'] != report['lock_sha256']:
        raise ValueError('Lockfiles changed during collection')
    summary = {'rust': len(locked), 'npm': report['npm']['external_entries'],
               'with_candidate_files': sum(bool(r['evidence']) for r in rows),
               'with_collection_issues': sum(bool(r['issues']) for r in rows),
               'declared_expressions': dict(sorted(Counter(r['license'] or '(not declared)' for r in rows).items()))}
    return {'schema': 1, 'scope': 'locked dependency candidates, not target-specific or legal approval',
            'lock_sha256': report['lock_sha256'], 'summary': summary, 'packages': rows,
            'manual_review_required': ['all license terms and alternatives', 'Syntect embedded grammars',
                                       'Tauri JS bundled helpers', 'native libraries and final package contents',
                                       'copyright and notices embedded in source']}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('output', type=Path, help='new directory for review evidence (must not exist)')
    args = parser.parse_args()
    output = args.output.expanduser().absolute()
    try:
        if output.exists() or output.is_symlink():
            raise ValueError('Output already exists; choose a new directory')
        before = inventory(ROOT)['lock_sha256']
        result = subprocess.run(['cargo', 'metadata', '--manifest-path', 'src-tauri/Cargo.toml',
                                 '--format-version', '1', '--locked', '--offline', '--features', 'custom-protocol'],
                                cwd=ROOT, check=True, stdout=subprocess.PIPE, text=True)
        if inventory(ROOT)['lock_sha256'] != before:
            raise ValueError('Lockfiles changed during metadata collection')
        output.mkdir()
        report = collect(ROOT, output, json.loads(result.stdout))
        with (output / 'report.json').open('x', encoding='utf-8') as handle:
            json.dump(report, handle, ensure_ascii=False, indent=2)
            handle.write('\n')
        print(json.dumps(report['summary'], ensure_ascii=False, indent=2))
        print('Review required; report.json is not distribution approval.')
        return 2 if report['summary']['with_collection_issues'] else 0
    except (OSError, ValueError, TypeError, KeyError, subprocess.CalledProcessError) as exc:
        parser.exit(1, f'Collection failed ({type(exc).__name__}): {exc}\n'
                    'No completed report means the output is incomplete. Use a fresh directory.\n')


if __name__ == '__main__':
    raise SystemExit(main())
