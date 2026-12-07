"""Exercise the collector offline with synthetic package sources."""
import json
from pathlib import Path
import shutil
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / 'scripts'))
from collect_licenses import collect, evidence, digest
from dependency_inventory import inventory


class LicenseCollectionTests(unittest.TestCase):
    def test_candidates_preserve_bytes_and_reject_outside_paths(self):
        with tempfile.TemporaryDirectory() as tmp:
            base = Path(tmp) / 'pkg'
            base.mkdir()
            (base / 'LICENSE-MIT').write_bytes(b'original\r\n')
            (base / 'LICENSES').mkdir()
            (base / 'LICENSES' / 'MIT.txt').write_bytes(b'nested')
            (base / 'src.rs').write_bytes(b'not a notice')
            (Path(tmp) / 'outside').write_bytes(b'private')
            (base / 'NOTICE').symlink_to(Path(tmp) / 'outside')
            files, issues = evidence(base, '../outside')
            self.assertEqual(dict(files), {Path('LICENSE-MIT'): b'original\r\n',
                                           Path('LICENSES/MIT.txt'): b'nested'})
            self.assertIn('unavailable_or_outside_package_evidence', issues)

    def test_real_lock_coverage_and_missing_sources_are_explicit(self):
        with tempfile.TemporaryDirectory() as tmp:
            base = Path(tmp)
            root = base / 'project'
            for rel in ('src-tauri/Cargo.toml', 'src-tauri/Cargo.lock', 'package.json', 'package-lock.json'):
                dest = root / rel
                dest.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(ROOT / rel, dest)
            inv = inventory(root)
            p = next(p for p in inv['rust']['packages'] if p['name'] == 'syntect')
            pkg = base / 'syntect'
            pkg.mkdir()
            (pkg / 'Cargo.toml').write_text(f'[package]\nname="syntect"\nversion="{p["version"]}"\nlicense="MIT"\n')
            data = b'fixture license\r\n'
            (pkg / 'LICENSE.txt').write_bytes(data)
            (pkg / 'Readme.md').write_text('grammar evidence')
            npm = root / 'node_modules' / '@tauri-apps' / 'api'
            npm.mkdir(parents=True)
            (npm / 'package.json').write_text(json.dumps({'name':'@tauri-apps/api', 'version':'2.13.0', 'license':'Apache-2.0 OR MIT'}))
            (npm / 'NOTICE').write_bytes(b'fixture notice')
            output = base / 'output'
            output.mkdir()
            metadata = {'packages': [dict(p, manifest_path=str(pkg / 'Cargo.toml'), license='MIT', license_file=None)]}
            report = collect(root, output, metadata)
            self.assertEqual(len(report['packages']), inv['rust']['external_entries'] + inv['npm']['external_entries'])
            self.assertEqual(report['summary']['with_candidate_files'], 2)
            self.assertEqual(report['summary']['with_collection_issues'], len(report['packages']) - 2)
            row = next(r for r in report['packages'] if r['name'] == 'syntect')
            license = next(e for e in row['evidence'] if e['file'].endswith('LICENSE.txt'))
            self.assertEqual((output / license['file']).read_bytes(), data)
            self.assertEqual(license['sha256'], digest(data))
            self.assertNotIn(str(base), json.dumps(report))
            self.assertEqual(report['lock_sha256'], inventory(root)['lock_sha256'])
            with self.assertRaises(FileExistsError):
                collect(root, output, metadata)
            with self.assertRaises(ValueError):
                collect(root, base / 'unused', {'packages': [dict(metadata['packages'][0], version='0.0.0')]})


if __name__ == '__main__':
    unittest.main()
