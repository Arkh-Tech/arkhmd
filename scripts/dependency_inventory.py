#!/usr/bin/env python3
"""Offline inventory of the locked ArkhMD dependency set (Python 3.11+)."""
import argparse
import hashlib
import json
from pathlib import Path
import tomllib

ROOT = Path(__file__).resolve().parents[1]


def inventory(root=ROOT):
    rust_lock = (root / 'src-tauri/Cargo.lock').read_bytes()
    npm_lock = (root / 'package-lock.json').read_bytes()
    manifest = tomllib.loads((root / 'src-tauri/Cargo.toml').read_text(encoding='utf-8'))
    frontend = json.loads((root / 'package.json').read_text(encoding='utf-8'))
    cargo = tomllib.loads(rust_lock.decode('utf-8'))
    npm = json.loads(npm_lock)
    if manifest['package']['name'] != 'arkhmd' or frontend['name'] != 'arkhmd':
        raise ValueError('Expected ArkhMD manifests')
    packages = cargo['package']
    project = [p for p in packages if p['name'] == 'arkhmd' and 'source' not in p]
    if len(project) != 1 or project[0]['version'] != manifest['package']['version']:
        raise ValueError('Cargo root does not match manifest')
    direct = []
    tables = [(None, manifest)] + list(manifest.get('target', {}).items())
    for target, table in tables:
        for role in ('dependencies', 'build-dependencies', 'dev-dependencies'):
            for alias, spec in table.get(role, {}).items():
                name = spec.get('package', alias) if isinstance(spec, dict) else alias
                pin = spec['version'] if isinstance(spec, dict) else spec
                if not pin.startswith('='):
                    raise ValueError(f'Expected exact Rust pin: {name}')
                version = pin[1:]
                matches = [p for p in packages if p['name'] == name and p['version'] == version]
                if len(matches) != 1:
                    raise ValueError(f'Lock mismatch or ambiguous Rust package: {name}')
                # Cargo.lock uses a bare name for an unambiguous dependency,
                # or a name + version (+ source) when disambiguation is needed.
                if not any(d == name or d.startswith(f'{name} {version}') and
                           d.split()[1] == version for d in project[0].get('dependencies', [])):
                    raise ValueError(f'Rust direct dependency missing from root lock: {name}')
                direct.append({'name': name, 'version': version, 'role': role, 'target': target})
    external = [p for p in packages if p is not project[0]]
    npm_packages = npm['packages']
    npm_root = npm_packages['']
    if (npm_root.get('name') != frontend['name'] or
            npm_root.get('version') != frontend['version']):
        raise ValueError('npm root does not match manifest')
    npm_direct = []
    for role in ('dependencies', 'devDependencies', 'optionalDependencies'):
        declared = frontend.get(role, {})
        if declared != npm_root.get(role, {}):
            raise ValueError(f'npm root mismatch: {role}')
        for name, version in declared.items():
            if npm_packages[f'node_modules/{name}']['version'] != version:
                raise ValueError(f'npm version mismatch: {name}')
            npm_direct.append({'name': name, 'version': version, 'role': role})
    npm_external = [{'path': path, 'version': p['version'], 'license': p.get('license'),
                     'dev': p.get('dev', False), 'integrity': p.get('integrity')}
                    for path, p in sorted(npm_packages.items()) if path]
    return {
        'schema': 1,
        'scope': 'lockfile inventory; not target-resolved, license audit or vulnerability scan',
        'lock_sha256': {'Cargo.lock': hashlib.sha256(rust_lock).hexdigest(),
                        'package-lock.json': hashlib.sha256(npm_lock).hexdigest()},
        'rust': {'external_entries': len(external),
                 'unique_external_names': len({p['name'] for p in external}),
                 'direct': direct,
                 'packages': [{k: p[k] for k in ('name', 'version', 'source', 'checksum', 'dependencies') if k in p}
                              for p in external]},
        'npm': {'external_entries': len(npm_external), 'direct': npm_direct, 'packages': npm_external},
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--summary', action='store_true', help='Omit the full package lists')
    args = parser.parse_args()
    try:
        report = inventory()
    except (OSError, ValueError, KeyError, TypeError) as exc:
        parser.exit(1, f'Inventory failed: {type(exc).__name__}: {exc}\n')
    if args.summary:
        for ecosystem in ('rust', 'npm'):
            del report[ecosystem]['packages']
    print(json.dumps(report, indent=2, ensure_ascii=False))


if __name__ == '__main__':
    main()
