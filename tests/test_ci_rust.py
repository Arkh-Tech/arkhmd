"""Test CI toolchain selection without installing Rust or contacting a registry."""
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

SCRIPT = Path(__file__).resolve().parents[1] / 'scripts/ci-rust.sh'


@unittest.skipUnless(sys.platform.startswith('linux') and shutil.which('bash'), 'Linux Bash fixture')
class CiRustTests(unittest.TestCase):
    def test_selection_requires_explicit_number_and_preserves_failure(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            log = root / 'calls'
            output = root / 'env'
            output.touch()
            fake = root / 'rustup'
            fake.write_text('#!/bin/bash\nprintf "%s\\n" "$*" >> "$CI_TEST_LOG"\nexit "${CI_TEST_STATUS:-0}"\n')
            fake.chmod(0o700)
            env = dict(os.environ, PATH=f'{root}:{os.environ["PATH"]}',
                       GITHUB_ENV=str(output), CI_TEST_LOG=str(log))
            for value in ('', 'stable', 'nightly', '1.99', '--help', '1.2.3\nOTHER=bad'):
                result = subprocess.run(['bash', str(SCRIPT)], env=dict(env, ARKHMD_CI_RUST_TOOLCHAIN=value),
                                        capture_output=True, text=True)
                self.assertEqual(result.returncode, 2, value)
                self.assertFalse(log.exists())
                self.assertEqual(output.read_bytes(), b'')
            result = subprocess.run(['bash', str(SCRIPT)], env=dict(env, ARKHMD_CI_RUST_TOOLCHAIN='1.2.3', CI_TEST_STATUS='9'),
                                    capture_output=True, text=True)
            self.assertEqual(result.returncode, 9)
            self.assertEqual(output.read_bytes(), b'')
            log.unlink()
            result = subprocess.run(['bash', str(SCRIPT)], env=dict(env, ARKHMD_CI_RUST_TOOLCHAIN='1.2.3'),
                                    capture_output=True, text=True)
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual(log.read_text().splitlines(), [
                'toolchain install 1.2.3 --profile minimal --component rustfmt --component clippy',
                'run 1.2.3 rustc --version',
            ])
            self.assertEqual(output.read_text(), 'RUSTUP_TOOLCHAIN=1.2.3\n')
