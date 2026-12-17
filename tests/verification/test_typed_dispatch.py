"""Source and report admission for nested Store dispatch over typed cells."""
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import kani
import run_receipt
import source_kani
import typed_dispatch as typed
from rust_source import complete_item


class TypedDispatchTests(unittest.TestCase):
    def test_isolated_driver_keeps_all_controls_and_bounds(self):
        self.assertTrue(set(source_kani.INPUTS) <= set(typed.inputs()))
        self.assertEqual(set(typed.SUITES), {'proof', *typed.NEGATIVES})
        for suite, harnesses in typed.SUITES.items():
            with self.subTest(suite=suite), patch.object(source_kani, 'run') as driver:
                typed.run(suite)
                driver.assert_called_once_with(
                    'typed-dispatch', suite, harnesses, scope=typed.SCOPE, inputs=typed.inputs,
                    audit=typed.audit_source, stage=typed.staged_sources, negative=typed.NEGATIVES.get(suite),
                    cbmc_args=('--unwindset', 'memcmp.0:36'), seconds=150 if suite == 'proof' else 90)

    def test_exact_dispatch_view_and_guard_bodies(self):
        files = typed.staged_sources('proof')
        self.assertEqual(files['reducer.rs'], (typed.STORE / 'reducer.rs').read_bytes())
        transition = (typed.STORE / 'binding/transition.rs').read_bytes()
        self.assertEqual(files['binding/transition.rs'], transition.replace(b'Scope, hylix};', b'Scope};')
                         .replace(b'owners!(hylix, HylixData, Read);', b''))
        binding = (typed.STORE / 'binding.rs').read_bytes()
        self.assertTrue(files['binding.rs'].endswith(binding[binding.index(b'pub struct Memory<'):]))
        main = files['main.rs'].decode()
        for filename, declarations in (
            ('lib.rs', ('impl<M: ModuleMemory> ModuleRef<M>', "impl<T> Drop for Data<'_, T>",
                        "impl<T> Drop for DataMut<'_, T>", 'pub(crate) fn fatal(')),
            ('backend.rs', ('pub(crate) fn resolve_bound(', 'pub(crate) fn slot(')),
            ('scope.rs', ('pub(crate) fn resolve<M: ModuleMemory>', 'fn no_loans(')),
        ):
            original = (typed.STORE / filename).read_text()
            for declaration in declarations:
                with self.subTest(declaration=declaration):
                    self.assertIn(complete_item(original, declaration), main)
        self.assertEqual(files['accounts.rs'], (typed.PROOFS / 'accounts.rs').read_bytes())

    def test_exact_mutations_cannot_replace_positive_stage(self):
        normal = typed.staged_sources('proof')
        original = normal['accounts.rs']
        changed = {
            'reverse-negative': original.replace(b'pure(from, debit', b'pure(to, debit')
                                        .replace(b'pure(to, credit', b'pure(from, credit'),
            'omit-negative': original.replace(b'pure(to, credit, install)', b'pure(to, credit, |_, _| {})'),
            'early-negative': original.replace(b'reducer::dispatch(&amount, &(source, (destination,)))',
                                                b'match reducer::dispatch(&amount, &source)? { Ok(()) => '
                                                b'reducer::dispatch(&amount, &destination), Err(e) => Ok(Err(e)) }'),
        }
        with tempfile.TemporaryDirectory() as work:
            out = Path(work)
            for name, data in normal.items():
                target = out / name
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_bytes(data)
            run_receipt.verify_staged(out, source_kani.hashes(normal))
            for suite in typed.NEGATIVES:
                with self.subTest(suite=suite):
                    expected = dict(normal)
                    if suite == 'loan-negative':
                        drop = complete_item(normal['main.rs'].decode(), "impl<T> Drop for DataMut<'_, T>").encode()
                        expected['main.rs'] = normal['main.rs'].replace(drop, drop.replace(b'self.cx.unloan();', b''))
                    else:
                        expected['accounts.rs'] = changed[suite]
                    self.assertNotEqual(expected, normal)
                    self.assertEqual(typed.staged_sources(suite), expected)
                    with self.assertRaisesRegex(RuntimeError, 'Staged input changed'):
                        run_receipt.verify_staged(out, source_kani.hashes(typed.staged_sources(suite)))

    def test_rejects_unreviewed_production_or_adapter_change(self):
        for path in (*typed.SDK, *typed.ADAPTERS):
            self.assertIn(path, typed.inputs())
            actual_sha = kani.sha
            with self.subTest(path=path), patch.object(kani, 'sha', lambda p: '0' * 64 if p == path else actual_sha(p)):
                with self.assertRaisesRegex(RuntimeError, 'source changed since review'):
                    typed.audit_source()

    def test_assertions_guards_and_covers_are_required(self):
        manifest = typed.audit_source()
        expected = {'balances': (9, 5), 'conflicting_destination': (8, 2),
                    'wrong_commit': (6, 1), 'premature_debit': (6, 1), 'leaked_counter': (2, 1)}
        for suite, harnesses in typed.SUITES.items():
            inventory = kani.kani_obligations.required(typed.PREFIX + suite, harnesses, manifest=manifest)
            for name, items in inventory.items():
                covers = sum(item.category == 'cover' for item in items)
                self.assertEqual((len(items) - covers, covers), expected[name])
                if suite in typed.NEGATIVES:
                    self.assertEqual(sum(item.description == ('"' + typed.NEGATIVES[suite] + '"',)
                                         for item in items), 1)
                checks = [item.check() for item in items]
                kani.kani_obligations.validate(checks, items, name)
                for index in range(len(checks)):
                    with self.assertRaisesRegex(RuntimeError, 'required'):
                        kani.kani_obligations.validate(checks[:index] + checks[index + 1:], items, name)
