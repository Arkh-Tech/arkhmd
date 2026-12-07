"""Check stress fixture generation without launching the desktop reader."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

SCRIPT = Path(__file__).resolve().parents[1] / 'scripts/stress_fixtures.py'
LIMIT = 2 * 1024 * 1024


class StressFixturesTests(unittest.TestCase):
    def test_boundaries_and_deterministic_offline_content(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            reports = []
            for name in ('first', 'second'):
                result = subprocess.run([sys.executable, str(SCRIPT), str(root / name)],
                                        check=True, capture_output=True, text=True)
                self.assertNotIn(directory, result.stdout)
                reports.append(json.loads(result.stdout))
            self.assertEqual(reports[0], reports[1])
            files = reports[0]['files']
            self.assertEqual(len(files), 76)
            self.assertEqual(files['boundary-2m.md']['bytes'], LIMIT)
            self.assertEqual(files['over-limit.md']['bytes'], LIMIT + 1)
            self.assertEqual(files['over-limit.md']['expected'], 'reject')
            for name, info in files.items():
                raw = (root / 'first' / name).read_bytes()
                self.assertEqual(raw, (root / 'second' / name).read_bytes())
                self.assertEqual(len(raw), info['bytes'])
                self.assertNotIn(b'http', raw)
                self.assertNotIn(b'![', raw)
                if info['expected'] != 'reject':
                    raw.decode('utf-8')
                    self.assertLessEqual(len(raw), LIMIT)
                    self.assertNotIn(b'\x00', raw)
            self.assertEqual((root / 'first/headings.md').read_bytes().count(b'## Repeated'), 4096)
            self.assertEqual((root / 'first/code-limits.md').read_bytes().count(b'```text\n'), 1020)
            self.assertEqual(sum(info['expected'] == 'session' for info in files.values()), 65)
            with self.assertRaises(UnicodeDecodeError):
                (root / 'first/invalid-utf8.md').read_text(encoding='utf-8')
            self.assertIn(b'\x00', (root / 'first/nul.md').read_bytes())

    def test_refuses_existing_directory_without_modification(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            marker = root / 'boundary-2m.md'
            marker.write_bytes(b'keep')
            result = subprocess.run([sys.executable, str(SCRIPT), directory], capture_output=True)
            self.assertNotEqual(result.returncode, 0)
            self.assertEqual(marker.read_bytes(), b'keep')
            self.assertEqual(list(root.iterdir()), [marker])


if __name__ == '__main__':
    unittest.main()
