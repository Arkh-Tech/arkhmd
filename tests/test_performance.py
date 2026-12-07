"""Tests for offline diagnostic helpers, not measurements of the real WebView."""
import importlib.util
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
SCRIPT = ROOT / 'scripts/performance.py'
SPEC = importlib.util.spec_from_file_location('performance', SCRIPT)
perf = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(perf)


def stat(pid, parent, start, user=10, system=5):
    fields = ['0'] * 50
    fields[0] = 'S'
    fields[1] = str(parent)
    fields[11] = str(user)
    fields[12] = str(system)
    fields[19] = str(start)
    return f'{pid} (a tricky ) name) ' + ' '.join(fields)


class PerformanceTests(unittest.TestCase):
    def test_stat_and_descendants(self):
        self.assertEqual(perf.parse_stat(stat(42, 1, 123)), (42, 1, 123, 15))
        table = {42: (1, 123, 15), 43: (42, 124, 0), 44: (43, 125, 0), 99: (1, 99, 0)}
        self.assertEqual(perf.descendants(table, 42), {42, 43, 44})

    def test_memory_and_cpu_do_not_attribute_reused_pids(self):
        old = {(42, 1): (10, 100, 50), (43, 2): (20, 90, 40)}
        new = {(42, 1): (60, 110, 55), (43, 3): (400, 95, None)}
        sample = perf.interval(old, new, 2, 100)
        self.assertEqual(sample['cpu_percent_one_core'], 25)
        self.assertEqual(sample['rss_kib_sum'], 205)
        self.assertIsNone(sample['pss_kib_sum'])
        self.assertTrue(sample['process_set_changed'])
        self.assertIsNone(perf.summarize([sample], 'pss_kib_sum'))

    def test_snapshot_skips_unrelated_process_and_reused_root(self):
        with tempfile.TemporaryDirectory() as directory:
            proc = Path(directory)
            for pid, parent, start in [(42, 1, 123), (43, 42, 124), (99, 1, 99)]:
                path = proc / str(pid)
                path.mkdir()
                (path / 'stat').write_text(stat(pid, parent, start))
                (path / 'status').write_text('VmRSS: 100 kB\n')
                (path / 'smaps_rollup').write_text('Pss: 50 kB\n')
            rows = perf.snapshot(proc, 42, 123)
            self.assertEqual(set(rows), {(42, 123), (43, 124)})
            self.assertEqual(perf.sum_known(rows, 2), 100)
            self.assertIsNone(perf.snapshot(proc, 42, 999))

    def test_fixtures_are_bounded_deterministic_and_not_overwritten(self):
        with tempfile.TemporaryDirectory() as directory:
            target = Path(directory) / 'fixtures'
            cmd = [sys.executable, str(SCRIPT), 'fixtures', str(target)]
            result = subprocess.run(cmd, capture_output=True, text=True, check=True)
            report = json.loads(result.stdout)
            self.assertEqual(len(report['files']), 6)
            for name, size in report['files'].items():
                raw = (target / name).read_bytes()
                self.assertEqual(len(raw), size)
                self.assertLessEqual(size, 2 * 1024 * 1024)
                self.assertNotIn(b'http', raw)
                self.assertNotIn(b'![', raw)
            before = (target / 'code-rust.md').read_bytes()
            self.assertNotEqual(subprocess.run(cmd, capture_output=True).returncode, 0)
            self.assertEqual((target / 'code-rust.md').read_bytes(), before)

    @unittest.skipUnless(sys.platform.startswith('linux') and shutil.which('sleep'), 'Linux /proc')
    def test_real_sampling_on_substitute_process(self):
        with tempfile.TemporaryDirectory() as directory:
            binary = Path(directory) / 'arkhmd'
            shutil.copy2(shutil.which('sleep'), binary)
            with subprocess.Popen([str(binary), '15']) as process:
                try:
                    result = subprocess.run([sys.executable, str(SCRIPT), 'sample', '--pid', str(process.pid), '--seconds', '2', '--label', 'welcome'], capture_output=True, text=True, check=True, timeout=10)
                    report = json.loads(result.stdout)
                    self.assertGreaterEqual(len(report['samples']), 1)
                    self.assertEqual(report['samples'][0]['processes'], 1)
                    self.assertGreater(report['rss_kib_sum']['median'], 0)
                    self.assertNotIn(directory, result.stdout)
                    self.assertIsNone(process.poll())
                finally:
                    process.terminate()


if __name__ == '__main__':
    unittest.main()
