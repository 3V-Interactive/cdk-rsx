"""Tiny owned fixtures reject replacement without modifying installed tools."""
from pathlib import Path
import copy
import hashlib
import io
import os
import tarfile
import tempfile
import unittest
from unittest.mock import patch

import kani_install as install


class Installation(unittest.TestCase):
    def setUp(self):
        self.directory = tempfile.TemporaryDirectory()
        self.addCleanup(self.directory.cleanup)
        self.temp = Path(self.directory.name)
        self.pin = {
            'version': 'test', 'target': 'native-test', 'rust_toolchain': 'nightly-test',
            'home_dir': 'kani-fixed-home', 'cbmc_version': 'test-cbmc-version',
        }
        self.release = self.temp / 'kani-fixed-home/kani-test'
        self.native = self.temp / 'native-toolchain'
        self.launcher = self.temp / 'kani-launcher/bin'
        for path, value in (
            (self.release / 'bin/kani-compiler', b'kani version test executable'),
            (self.release / 'bin/cbmc', b'cbmc version test executable'),
            (self.release / 'library/model.rs', b'assumed model semantics'),
            (self.release / 'rust-toolchain-version', b'nightly-test\n'),
            (self.native / 'bin/rustc', b'rustc version test executable'),
            (self.native / 'lib/driver.so', b'compiler driver library'),
            (self.native / 'libexec/helper', b'compiler helper'),
            (self.native / 'lib/rustlib/native-test/lib/std.rmeta', b'native std contracts'),
            (self.launcher / 'kani', b'kani bootstrap executable'),
            (self.launcher / 'cargo-kani', b'cargo-kani bootstrap executable'),
        ):
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(value)
            if '/bin/' in str(path):
                path.chmod(0o755)
        self.archive = self.temp / 'kani-test.tar.gz'
        with tarfile.open(self.archive, 'w:gz') as bundle:
            bundle.add(self.release, arcname='kani-test')
        self.pin['bundle_sha256'] = install.file_hash(self.archive)
        self.original_backend = (self.release / 'bin/cbmc').read_bytes()
        self.fixed_backend = b'corrected cbmc version test executable'
        (self.release / 'bin/cbmc').write_bytes(self.fixed_backend)
        self.source_patch = self.temp / 'cbmc-nested-offset.patch'
        self.source_patch.write_bytes(b'reviewed nested-offset correction\n')
        (self.release / 'toolchain').symlink_to(self.native, target_is_directory=True)
        home = self.temp / 'rustup/toolchains'
        home.mkdir(parents=True)
        (home / 'nightly-test').symlink_to(self.native, target_is_directory=True)
        self.closure = {
            'schema': 2, 'version': 'test', 'target': 'native-test',
            'rust_toolchain': 'nightly-test',
            'native_rust_sha256': install.digest(install.rust_inventory(self.native, 'native-test')),
            'launcher_sha256': install.digest(install.inventory(self.launcher)),
            'backend': {'source_commit': 'a' * 40, 'patch_sha256': install.file_hash(self.source_patch),
                        'size': len(self.fixed_backend), 'sha256': hashlib.sha256(self.fixed_backend).hexdigest()},
        }
        for name, value in (('PIN', self.pin), ('CLOSURE', self.closure), ('PATCH', self.source_patch)):
            change = patch.object(install, name, value)
            change.start()
            self.addCleanup(change.stop)

    def reject(self):
        with self.assertRaises(RuntimeError):
            install.capture(self.temp)

    def test_complete_fixture_and_consumption_recheck(self):
        identity = install.capture(self.temp)
        self.assertEqual(identity['release_files'], 4)
        self.assertEqual(identity['native_rust_files'], 4)
        self.assertEqual(identity['launcher_files'], 2)
        self.assertNotEqual(identity['release_sha256'], identity['base_release_sha256'])
        self.assertEqual(identity['backend']['base_sha256'], hashlib.sha256(self.original_backend).hexdigest())
        self.assertEqual(identity['backend']['sha256'], hashlib.sha256(self.fixed_backend).hexdigest())
        install.verify(identity, self.temp)

    def test_only_exact_corrected_backend_is_accepted(self):
        backend = self.release / 'bin/cbmc'
        for value in (self.original_backend, b'different corrected version test executable',
                      b'X' * len(self.fixed_backend)):
            with self.subTest(value=value):
                backend.write_bytes(value)
                self.reject()

    def test_archived_backend_cannot_be_redeclared_as_the_correction(self):
        (self.release / 'bin/cbmc').write_bytes(self.original_backend)
        self.closure['backend'].update(size=len(self.original_backend),
            sha256=hashlib.sha256(self.original_backend).hexdigest())
        self.reject()

    def test_source_patch_changes_and_identical_byte_symlink_are_rejected(self):
        original = self.source_patch.read_bytes()
        self.source_patch.write_bytes(b'changed reviewed patch')
        self.reject()
        self.source_patch.write_bytes(original)
        target = self.temp / 'same-patch'
        self.source_patch.rename(target)
        self.source_patch.symlink_to(target)
        self.reject()

    def test_missing_or_wrong_typed_backend_pin_is_rejected(self):
        original = copy.deepcopy(self.closure['backend'])
        for key in original:
            with self.subTest(missing=key):
                self.closure['backend'] = {name: value for name, value in original.items() if name != key}
                self.reject()
        for key, value in (('size', True), ('size', 0), ('size', '37'), ('size', len(self.fixed_backend) + 1),
                           ('source_commit', 'x' * 40), ('sha256', 'x' * 64), ('sha256', '0' * 64),
                           ('patch_sha256', None), ('patch_sha256', '0' * 64), ('override', '/tmp/cbmc')):
            with self.subTest(key=key, value=value):
                self.closure['backend'] = {**original, key: value}
                self.reject()
        del self.closure['backend']
        self.reject()

    def test_saved_backend_and_base_release_identity_cannot_be_rewritten(self):
        original = install.capture(self.temp)
        for mutation in ('backend', 'base', 'source'):
            changed = copy.deepcopy(original)
            if mutation == 'backend':
                changed['backend']['sha256'] = hashlib.sha256(self.original_backend).hexdigest()
            elif mutation == 'base':
                changed['base_release_sha256'] = changed['release_sha256']
            else:
                changed['backend']['source_commit'] = 'b' * 40
            with self.subTest(mutation=mutation), self.assertRaises(RuntimeError):
                install.verify(changed, self.temp)

    def test_changed_authored_backend_provenance_invalidates_an_existing_identity(self):
        identity = install.capture(self.temp)
        self.closure['backend']['source_commit'] = 'b' * 40
        with self.assertRaises(RuntimeError):
            install.verify(identity, self.temp)

    def test_required_fixed_home_has_no_release_home_fallback(self):
        fixed = self.temp / 'kani-fixed-home'
        fixed.rename(self.temp / 'kani-home')
        self.reject()

    def test_home_pin_cannot_select_a_legacy_or_external_directory(self):
        for value in ('kani-home', '../outside', '/tmp/other-home', None):
            with self.subTest(home=value):
                self.pin['home_dir'] = value
                self.reject()
        del self.pin['home_dir']
        self.reject()

    def test_corrected_backend_symlink_or_nonexecutable_file_is_rejected(self):
        backend = self.release / 'bin/cbmc'
        backend.chmod(0o644)
        self.reject()
        backend.chmod(0o755)
        target = self.temp / 'same-cbmc'
        backend.rename(target)
        backend.symlink_to(target)
        self.reject()

    def test_same_version_backend_replacement_rejected(self):
        (self.release / 'bin/kani-compiler').write_bytes(b'kani version test altered exe')
        self.reject()

    def test_model_change_with_restored_size_and_timestamp_rejected(self):
        path = self.release / 'library/model.rs'
        before = path.stat()
        path.write_bytes(b'X' * before.st_size)
        os.utime(path, ns=(before.st_atime_ns, before.st_mtime_ns))
        self.reject()

    def test_native_compiler_library_and_sysroot_replacements_rejected(self):
        for relative in ('bin/rustc', 'lib/driver.so', 'lib/rustlib/native-test/lib/std.rmeta'):
            with self.subTest(relative=relative):
                path = self.native / relative
                original = path.read_bytes()
                path.write_bytes(b'changed same-version input')
                self.reject()
                path.write_bytes(original)

    def test_launcher_replacement_rejected(self):
        (self.launcher / 'kani').write_bytes(b'changed bootstrap same-version executable')
        self.reject()

    def test_extra_and_deleted_release_inputs_rejected(self):
        extra = self.release / 'library/extra.rs'
        extra.write_bytes(b'unreviewed model')
        self.reject()
        extra.unlink()
        (self.release / 'library/model.rs').unlink()
        self.reject()

    def test_extra_native_library_and_launcher_rejected(self):
        extra = self.native / 'lib/another-driver.so'
        extra.write_bytes(b'extra compiler library')
        self.reject()
        extra.unlink()
        (self.launcher / 'extra-executable').write_bytes(b'extra launcher')
        self.reject()

    def test_interior_symlink_rejected_even_with_identical_contents(self):
        model = self.release / 'library/model.rs'
        target = self.temp / 'identical.rs'
        target.write_bytes(model.read_bytes())
        model.unlink()
        model.symlink_to(target)
        self.reject()

    def test_mode_change_is_not_silently_accepted(self):
        (self.release / 'bin/kani-compiler').chmod(0o644)
        self.reject()

    def test_untrusted_archive_rejected_before_parsing(self):
        self.archive.write_bytes(b'changed archive, retaining the expected pin')
        with patch.object(install, 'release_inventory', side_effect=AssertionError('must not parse')):
            self.reject()

    def test_pinned_archive_still_rejects_traversal_and_links(self):
        for name, kind in (('kani-test/../escape', tarfile.REGTYPE),
                           ('kani-test/link', tarfile.SYMTYPE)):
            with self.subTest(name=name):
                with tarfile.open(self.archive, 'w:gz') as bundle:
                    item = tarfile.TarInfo(name)
                    item.type = kind
                    item.linkname = '../other'
                    item.size = 1 if kind == tarfile.REGTYPE else 0
                    bundle.addfile(item, io.BytesIO(b'x') if item.size else None)
                self.pin['bundle_sha256'] = install.file_hash(self.archive)
                self.reject()

    def test_duplicate_archive_members_rejected(self):
        with tarfile.open(self.archive, 'w:gz') as bundle:
            for _ in range(2):
                item = tarfile.TarInfo('kani-test/same')
                item.size = 1
                bundle.addfile(item, io.BytesIO(b'x'))
        self.pin['bundle_sha256'] = install.file_hash(self.archive)
        self.reject()

    def test_missing_or_shared_rustup_home_rejected_without_installing(self):
        home = self.temp / 'rustup'
        home.rename(self.temp / 'other-home')
        self.reject()
        home.symlink_to(self.temp / 'other-home', target_is_directory=True)
        self.reject()

    def test_missing_pin_and_redirected_toolchain_rejected(self):
        pin = self.temp / 'rustup/toolchains/nightly-test'
        pin.unlink()
        self.reject()
        other = self.temp / 'other-rust'
        (other / 'bin').mkdir(parents=True)
        (other / 'bin/rustc').write_bytes(b'different compiler')
        pin.symlink_to(other, target_is_directory=True)
        self.reject()

    def test_saved_identity_is_not_a_trusted_receipt(self):
        identity = install.capture(self.temp)
        (self.release / 'library/model.rs').write_bytes(b'changed after admission')
        with self.assertRaises(RuntimeError):
            install.verify(identity, self.temp)

    def test_missing_extra_and_wrong_typed_identity_fields_rejected(self):
        identity = install.capture(self.temp)
        for change in ('missing', 'extra', 'bool'):
            value = copy.deepcopy(identity)
            if change == 'missing':
                del value['release_sha256']
            elif change == 'extra':
                value['trusted'] = True
            else:
                value['schema'] = True
            with self.subTest(change=change), self.assertRaises(RuntimeError):
                install.verify(value, self.temp)

    def test_closure_pin_cannot_silently_select_another_target(self):
        self.closure['target'] = 'different-target'
        self.reject()


if __name__ == '__main__':
    unittest.main()
