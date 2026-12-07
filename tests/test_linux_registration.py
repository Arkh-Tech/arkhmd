"""Isolated tests; never write to the real user's application menu."""
import os
import json
import shlex
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parent.parent
SCRIPT = ROOT / 'scripts/register-linux.py'


@unittest.skipUnless(sys.platform.startswith('linux'), 'Linux desktop registration')
class RegistrationTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.binary = self.root / 'pasta com espaço e ação' / 'arkhmd'
        self.binary.parent.mkdir()
        self.binary.write_text('#!/bin/sh\nexit 0\n', encoding='utf-8')
        self.binary.chmod(0o755)
        self.home = self.root / 'data'
        self.entry = self.home / 'applications/br.com.arkhtech.arkhmd.desktop'
        self.env = {**os.environ, 'XDG_DATA_HOME': str(self.home), 'PATH': str(self.root),
                    'XDG_DATA_DIRS': str(self.root / 'system')}

    def run_script(self, binary=None, *, compat=False, mode=None, update=False):
        return subprocess.run([sys.executable, str(SCRIPT), '--binary', str(binary or self.binary),
                               *(['--wayland-compat'] if compat else []),
                               *(['--graphics-mode', mode] if mode else []),
                               *(['--update-graphics-mode'] if update else [])],
                              env=self.env, capture_output=True, text=True, check=False)

    def test_registers_quoted_local_path_without_default_change(self):
        self.assertEqual(self.run_script().returncode, 0)
        text = self.entry.read_text(encoding='utf-8')
        self.assertIn(f'Exec="{self.binary}" %f\n', text)
        self.assertIn('MimeType=text/markdown;\n', text)
        self.assertFalse((self.home / 'applications/mimeapps.list').exists())
        self.assertEqual(self.run_script().returncode, 0)

    def test_compat_alias_preserves_primary_and_does_not_advertise_mime(self):
        self.assertEqual(self.run_script().returncode, 0)
        original = self.entry.read_bytes()
        alias = self.entry.with_name('arkhmd.desktop')
        self.assertFalse(alias.exists())
        self.assertEqual(self.run_script(compat=True).returncode, 0)
        self.assertEqual(self.entry.read_bytes(), original)
        text = alias.read_text(encoding='utf-8')
        self.assertIn('NoDisplay=true\n', text)
        self.assertIn('StartupWMClass=arkhmd\n', text)
        self.assertNotIn('MimeType=', text)
        self.assertIn(f'Exec="{self.binary}" %f\n', text)
        self.assertIn('Icon=', text)
        self.assertEqual(self.run_script(compat=True).returncode, 0)
        self.assertFalse((self.entry.parent / 'mimeapps.list').exists())

    def test_graphics_modes_update_both_entries_and_restore_original(self):
        self.assertEqual(self.run_script(compat=True).returncode, 0)
        alias = self.entry.with_name('arkhmd.desktop')
        originals = [p.read_bytes() for p in (self.entry, alias)]
        for mode, unset, enable in (
            ('dmabuf', 'WEBKIT_DISABLE_COMPOSITING_MODE', 'WEBKIT_DISABLE_DMABUF_RENDERER'),
            ('compositing', 'WEBKIT_DISABLE_DMABUF_RENDERER', 'WEBKIT_DISABLE_COMPOSITING_MODE'),
        ):
            self.assertEqual(self.run_script(mode=mode, update=True).returncode, 0)
            for path in (self.entry, alias):
                text = path.read_text(encoding='utf-8')
                self.assertIn(f'Exec=env -u {unset} {enable}=1 "{self.binary}" %f\n', text)
            self.assertIn('NoDisplay=true', alias.read_text())
            self.assertNotIn('MimeType=', alias.read_text())
            self.assertIn('MimeType=text/markdown;', self.entry.read_text())
        self.assertEqual(self.run_script(mode='system', update=True).returncode, 0)
        self.assertEqual([p.read_bytes() for p in (self.entry, alias)], originals)
        self.assertFalse((self.entry.parent / 'mimeapps.list').exists())

    def test_mode_change_requires_explicit_update_and_refuses_custom_alias(self):
        self.assertEqual(self.run_script(compat=True).returncode, 0)
        original = self.entry.read_bytes()
        self.assertNotEqual(self.run_script(compat=True, mode='dmabuf').returncode, 0)
        alias = self.entry.with_name('arkhmd.desktop')
        alias.write_text('custom alias')
        self.assertNotEqual(self.run_script(mode='dmabuf', update=True).returncode, 0)
        self.assertEqual(self.entry.read_bytes(), original)
        self.assertEqual(alias.read_text(), 'custom alias')

    def test_new_compat_registration_and_exec_arguments(self):
        self.assertEqual(self.run_script(mode='dmabuf', compat=True).returncode, 0)
        command = next(x[5:] for x in self.entry.read_text().splitlines() if x.startswith('Exec='))
        argv = shlex.split(command)
        self.assertEqual(argv[-2:], [str(self.binary), '%f'])
        self.assertEqual(argv[:4], ['env', '-u', 'WEBKIT_DISABLE_COMPOSITING_MODE',
                                    'WEBKIT_DISABLE_DMABUF_RENDERER=1'])
        self.assertNotEqual(self.run_script(mode='invalid').returncode, 0)
        self.assertNotEqual(self.run_script(update=True).returncode, 0)

    def test_launcher_passes_one_document_and_profile_to_process(self):
        # Real subprocess, fake executable: inspect its arguments and environment.
        self.binary.write_text(f'#!{sys.executable}\nimport os, sys, json\n'
                               'print(json.dumps([sys.argv[1:], os.getenv("WEBKIT_DISABLE_DMABUF_RENDERER"), '
                               'os.getenv("WEBKIT_DISABLE_COMPOSITING_MODE")]))\n')
        launcher = ROOT / 'scripts/linux_graphics.py'
        env = {**self.env, 'WEBKIT_DISABLE_DMABUF_RENDERER': 'original-d',
               'WEBKIT_DISABLE_COMPOSITING_MODE': 'original-c'}
        for mode, expected in [('system', ['original-d', 'original-c']),
                               ('dmabuf', ['1', None]), ('compositing', [None, '1'])]:
            result = subprocess.run([sys.executable, str(launcher), '--binary', str(self.binary),
                                     '--graphics-mode', mode, '--', 'ação com espaço.md'],
                                    env=env, capture_output=True, text=True, check=True)
            self.assertEqual(json.loads(result.stdout), [['--', 'ação com espaço.md'], *expected])
        self.assertEqual(env['WEBKIT_DISABLE_COMPOSITING_MODE'], 'original-c')

    def test_conflicting_alias_is_not_overwritten(self):
        self.entry.parent.mkdir(parents=True)
        alias = self.entry.with_name('arkhmd.desktop')
        alias.write_text('other application', encoding='utf-8')
        self.assertNotEqual(self.run_script(compat=True).returncode, 0)
        self.assertEqual(alias.read_text(), 'other application')
        self.assertFalse(self.entry.exists())

    def test_alias_symlink_and_system_entry_are_rejected(self):
        self.entry.parent.mkdir(parents=True)
        alias = self.entry.with_name('arkhmd.desktop')
        other = self.root / 'other'
        alias.symlink_to(other)
        self.assertNotEqual(self.run_script(compat=True).returncode, 0)
        self.assertFalse(other.exists())
        alias.unlink()
        system = self.root / 'system/applications/arkhmd.desktop'
        system.parent.mkdir(parents=True)
        system.write_text('system application', encoding='utf-8')
        self.assertNotEqual(self.run_script(compat=True).returncode, 0)
        self.assertFalse(alias.exists())
        self.assertFalse(self.entry.exists())

    def test_preserves_existing_different_entry(self):
        self.entry.parent.mkdir(parents=True)
        self.entry.write_text('existing', encoding='utf-8')
        self.assertNotEqual(self.run_script().returncode, 0)
        self.assertEqual(self.entry.read_text(), 'existing')

    def test_rejects_missing_or_unsafe_binary_path(self):
        self.assertNotEqual(self.run_script(self.root / 'missing').returncode, 0)
        unsafe = self.root / 'bad%f'
        unsafe.write_text('test')
        unsafe.chmod(0o755)
        self.assertNotEqual(self.run_script(unsafe).returncode, 0)
        self.assertFalse(self.entry.exists())

    def test_does_not_follow_existing_entry_symlink(self):
        self.entry.parent.mkdir(parents=True)
        other = self.root / 'other'
        other.write_text('existing')
        self.entry.symlink_to(other)
        self.assertNotEqual(self.run_script().returncode, 0)
        self.assertEqual(other.read_text(), 'existing')


if __name__ == '__main__':
    unittest.main()
