"""Source correspondence and nonvacuity controls for the pure reducer proof."""
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import kani
import rechain_pure as pure
import run_receipt
import source_kani


class PureReducerTests(unittest.TestCase):
    def test_exact_store_transition_and_rechain_adapter(self):
        positive = pure.staged_sources('proof')
        for path in (pure.STORE, pure.ADAPTER):
            self.assertEqual(positive[path], (pure.SDK / pure.SOURCES[path]).read_bytes())
        transition = (pure.SDK / pure.SOURCES[pure.TRANSITION]).read_bytes()
        self.assertEqual(positive[pure.TRANSITION], transition.replace(b'Scope, hylix};', b'Scope};')
                         .replace(b'owners!(hylix, HylixData, Read);', b''))
        self.assertIn(b'owners!(store, Data, Data);', positive[pure.TRANSITION])

    def test_only_the_control_can_substitute_another_owner(self):
        positive = pure.staged_sources('proof')
        expected = dict(positive)
        expected[pure.TRANSITION] = positive[pure.TRANSITION].replace(
            b'    owner: B,\n    lease: B::Lease,', b'    pub(crate) owner: B,\n    lease: B::Lease,')
        expected[pure.STORE] = positive[pure.STORE].replace(
            b'plan.commit()', b'let mut plan = plan; plan.owner = self.owner; plan.commit()')
        for path in (pure.TRANSITION, pure.STORE):
            self.assertNotEqual(expected[path], positive[path])
        self.assertEqual(pure.staged_sources('redirect-negative'), expected)

    def test_rejects_source_drift_even_in_omitted_regions(self):
        with tempfile.TemporaryDirectory() as directory:
            copy = Path(directory)
            for name in pure.SOURCES.values():
                path = copy / name
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_bytes((pure.SDK / name).read_bytes())
                self.assertIn(pure.SDK / name, pure.inputs())
            with patch.object(pure, 'SDK', copy):
                for name in pure.SOURCES.values():
                    with self.subTest(name=name):
                        path = copy / name
                        original = path.read_bytes()
                        path.write_bytes(original.replace(b'owners!(hylix', b'owners!(changed')
                                         if name == pure.SOURCES[pure.TRANSITION] else original + b'\n')
                        with self.assertRaisesRegex(RuntimeError, 'adapter review'):
                            pure.audit_source()
                        path.write_bytes(original)

    def test_rejects_redirect_or_changed_lease_write_order_and_chain_in_staging(self):
        with tempfile.TemporaryDirectory() as directory:
            out = Path(directory)
            positive = pure.staged_sources('proof')
            negative = pure.staged_sources('redirect-negative')
            for name, data in positive.items():
                path = out / name
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_bytes(data)
            run_receipt.verify_staged(out, source_kani.hashes(positive))
            for name, altered in (
                (pure.TRANSITION, negative[pure.TRANSITION]),
                (pure.STORE, negative[pure.STORE]),
                (pure.TRANSITION, positive[pure.TRANSITION].replace(b'drop(self.lease);', b'')),
                (pure.TRANSITION, positive[pure.TRANSITION].replace(b'apply(&mut *data, change);', b'')),
                (pure.STORE, positive[pure.STORE].replace(b'Err(error) => return Ok(Err(error))',
                                                          b'Err(error) => panic!()')),
                (pure.ADAPTER, positive[pure.ADAPTER].replace(b'authority.chain() != C::ID', b'false')),
            ):
                with self.subTest(name=name):
                    self.assertNotEqual(altered, positive[name])
                    (out / name).write_bytes(altered)
                    with self.assertRaisesRegex(RuntimeError, 'Staged input changed'):
                        run_receipt.verify_staged(out, source_kani.hashes(positive))
                    (out / name).write_bytes(positive[name])

    def test_registered_witnesses_and_counterexample(self):
        manifest = pure.audit_source()
        for suite, harnesses in pure.SUITES.items():
            inventory = kani.kani_obligations.required(pure.PREFIX + suite, harnesses, manifest=manifest)
            if suite == 'proof':
                self.assertEqual({name: (len(rows), sum(o.category == 'cover' for o in rows))
                                  for name, rows in inventory.items()},
                                 {'bound_transfer': (32, 11), 'nested_owners': (21, 4),
                                  'busy_descendant': (11, 2)})
                for name, obligations in inventory.items():
                    checks = [o.check() for o in obligations]
                    kani.kani_obligations.validate(checks, obligations, name)
                    for item in obligations:
                        missing = [c for c in checks if c != item.check()]
                        with self.assertRaisesRegex(RuntimeError, 'required ' + item.category):
                            kani.kani_obligations.validate(missing, obligations, name)
            else:
                (name, obligations), = inventory.items()
                marker, = obligations
                self.assertEqual(marker.description, ('"NEGATIVE_CONTROL_RECHAIN_REDIRECT"',))
                wrong_site = marker.check('Failure')
                wrong_site['location']['line'] = '1'
                with self.assertRaisesRegex(RuntimeError, 'required assertion'):
                    kani.kani_obligations.validate([wrong_site], obligations, name, negative=True)
