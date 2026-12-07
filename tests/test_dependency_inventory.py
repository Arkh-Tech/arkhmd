"""Offline inventory and maintenance regression tests."""
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
FILES = ('src-tauri/Cargo.toml', 'src-tauri/Cargo.lock', 'package.json', 'package-lock.json',
         'scripts/dependency_inventory.py', 'scripts/project-size.sh')


class DependencyInventoryTests(unittest.TestCase):
    def run_inventory(self, root, *args):
        return subprocess.run([sys.executable, str(root / FILES[4]), *args],
                              capture_output=True, text=True, cwd=root)

    def test_inventory_matches_locks_and_is_read_only(self):
        hashes = {Path(p).name: hashlib.sha256((ROOT / p).read_bytes()).hexdigest()
                  for p in FILES if p.endswith('lock') or p.endswith('lock.json')}
        full = self.run_inventory(ROOT)
        self.assertEqual(full.returncode, 0, full.stderr)
        report = json.loads(full.stdout)
        self.assertEqual(report['lock_sha256'], hashes)
        self.assertEqual(report['rust']['external_entries'], len(report['rust']['packages']))
        self.assertEqual(report['npm']['external_entries'], len(report['npm']['packages']))
        self.assertEqual(report['rust']['unique_external_names'],
                         len({p['name'] for p in report['rust']['packages']}))
        self.assertIn('tauri-build', {p['name'] for p in report['rust']['direct']})
        self.assertEqual(self.run_inventory(ROOT).stdout, full.stdout)
        for ecosystem in ('rust', 'npm'):
            del report[ecosystem]['packages']
        self.assertEqual(json.loads(self.run_inventory(ROOT, '--summary').stdout), report)
        self.assertEqual(hashes, {Path(p).name: hashlib.sha256((ROOT / p).read_bytes()).hexdigest()
                                  for p in FILES if p.endswith('lock') or p.endswith('lock.json')})

    def test_rejects_manifest_mismatch(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            for name in FILES:
                dest = root / name
                dest.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(ROOT / name, dest)
            manifest = root / 'package.json'
            original = manifest.read_text()
            package = json.loads(original)
            package['devDependencies']['typescript'] = '0.0.0'
            manifest.write_text(json.dumps(package))
            self.assertNotEqual(self.run_inventory(root).returncode, 0)
            manifest.write_text(original)
            cargo = root / 'src-tauri/Cargo.toml'
            cargo.write_text(cargo.read_text().replace('=2.13.0', '=0.0.0', 1))
            self.assertNotEqual(self.run_inventory(root).returncode, 0)

    @unittest.skipUnless(shutil.which('bash') and shutil.which('du'), 'requires Bash and du')
    def test_size_report_handles_missing_artifacts_without_creating_them(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / 'scripts').mkdir()
            script = root / FILES[5]
            shutil.copyfile(ROOT / FILES[5], script)
            result = subprocess.run(['bash', str(script)], check=True, capture_output=True, text=True)
            self.assertIn('ausente\tsrc-tauri/target/release/arkhmd', result.stdout)
            self.assertFalse((root / 'src-tauri').exists())


if __name__ == '__main__':
    unittest.main()
