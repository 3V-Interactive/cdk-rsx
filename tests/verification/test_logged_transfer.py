"""Source correspondence, control isolation and obligations for recorded Store dispatch."""
import unittest
from unittest.mock import patch

import kani
import logged_transfer as logged
from rust_source import complete_item


class LoggedTransferTests(unittest.TestCase):
    def test_only_the_commit_on_refusal_control_has_extra_time(self):
        self.assertEqual({name: logged.harness_seconds(name) for name in logged.SUITES},
                         {'proof': 300, 'payload-negative': 300, 'refusal-negative': 420,
                          'credit-negative': 300})

    def test_exact_dispatch_and_replay_bindings(self):
        files = logged.stage('proof')
        typed = logged.typed.staged_sources('proof')
        chain = logged.admission.stage('proof')
        for name in ('accounts.rs', 'binding.rs', 'binding/transition.rs', 'reducer.rs'):
            self.assertEqual(files[name], typed[name])
        for name in ('block_items.rs', 'memory_items.rs'):
            self.assertEqual(files[name], chain[name])
        self.assertEqual(files['history.rs'], chain['history.rs'] + b'\nuse crate::cdk_rsx_reactor;\n')
        self.assertEqual(files['cdk_rsx_reactor.rs'], logged.REACTOR.read_bytes())
        for signature in ('pub fn dispatch<C: Chain, R:', 'fn count(&self, id: u8,', "fn record<'s>("):
            item = complete_item(logged.admission.LIB.read_text(), signature)
            self.assertEqual(complete_item(files['logged.rs'].decode(), signature), item)
        self.assertNotIn(b'fn send(', files['logged.rs'])
        self.assertNotIn(b'RefCell<Row>', files['logged.rs'])
        self.assertIn(b'bytes: [u8; 8]', files['logged.rs'])
        self.assertIn(str(logged.PROOFS / 'cases.rs').encode(), files['logged.rs'])
        self.assertNotIn(b'typed-dispatch/cases.rs', files['main.rs'])

    def test_differing_store_bindings_cannot_be_composed(self):
        for name in ('reducer.rs', 'binding/transition.rs'):
            chain = logged.admission.stage('proof')
            chain[name] += b'// divergent selection'
            with patch.object(logged.admission, 'stage', return_value=chain):
                with self.assertRaisesRegex(RuntimeError, 'selection differs'):
                    logged.stage('proof')

    def test_inputs_pin_both_stages_and_the_error_conversion(self):
        paths = set(logged.inputs())
        self.assertTrue(set(logged.admission.inputs()) | set(logged.typed.inputs()) <= paths)
        self.assertTrue(set(logged.SOURCES) <= paths)
        sha = kani.sha
        for path in logged.SOURCES:
            with self.subTest(path=path), patch.object(kani, 'sha', lambda p: 'x' if p == path else sha(p)):
                with self.assertRaisesRegex(RuntimeError, 'source changed'):
                    logged.audit_source()

    def test_controls_change_exactly_one_site(self):
        proof = logged.stage('proof')
        self.assertEqual(set(logged.CONTROLS), {'refusal-negative', 'payload-negative', 'credit-negative'})
        for suite, (filename, old, new) in logged.CONTROLS.items():
            with self.subTest(suite=suite):
                mutated = logged.stage(suite)
                self.assertEqual(mutated[filename].count(new.encode()), 1)
                self.assertNotEqual(proof, mutated)
                mutated[filename] = mutated[filename].replace(new.encode(), old.encode())
                self.assertEqual(proof, mutated)

    def test_replay_guards_and_all_refusal_witnesses_are_mandatory(self):
        manifest = logged.audit_source()
        for suite, harnesses in logged.SUITES.items():
            name = 'logged::transfer_commit'
            entries = kani.kani_obligations.required('logged-transfer-' + suite, harnesses, manifest=manifest)
            self.assertEqual(set(entries), {name})
            items = entries[name]
            self.assertEqual(len(items), 15)
            self.assertEqual(sum(it.category == 'cover' for it in items), 7)
            checks = [it.check() for it in items]
            kani.kani_obligations.validate(checks, items, name)
            for i in range(len(checks)):
                with self.assertRaisesRegex(RuntimeError, 'required'):
                    kani.kani_obligations.validate(checks[:i] + checks[i + 1:], items, name)
