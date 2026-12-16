"""Source correspondence and nonvacuity controls for the pure reducer proof."""
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import kani
import rechain_pure as pure


class PureReducerTests(unittest.TestCase):
    def test_exact_adapter_and_projection_with_one_control_mutation(self):
        positive = pure.staged_sources('proof')
        self.assertEqual(positive['reducer.rs'], (pure.SDK / 'reducer.rs').read_bytes())
        adapter = (pure.SDK / pure.ADAPTER).read_bytes()
        self.assertEqual(positive[pure.ADAPTER], adapter.replace(b'use store::hylix;', b'')
                         .replace(b'owners!(hylix, HylixData, Read, Plain);', b''))
        self.assertIn(b'owners!(store, Data, Data);', positive[pure.ADAPTER])
        source = (pure.SDK / pure.PROJECTION).read_bytes()
        self.assertIn(source[source.index(b'pub trait Projection'):source.index(b'pub trait Plain')],
                      positive[pure.PROJECTION])
        self.assertTrue(positive[pure.PROJECTION].endswith(source[source.index(b'macro_rules! tuple'):]))
        changed = positive[pure.ADAPTER].replace(b'plan.owner.install(', b'self.owner.install(')
        self.assertNotEqual(changed, positive[pure.ADAPTER])
        self.assertEqual(pure.staged_sources('redirect-negative'), {**positive, pure.ADAPTER: changed})

    def test_rejects_source_drift_even_in_omitted_regions(self):
        with tempfile.TemporaryDirectory() as directory:
            copy = Path(directory)
            for name in pure.SOURCES:
                path = copy / name
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_bytes((pure.SDK / name).read_bytes())
                self.assertIn(pure.SDK / name, pure.inputs())
            with patch.object(pure, 'SDK', copy):
                for name in pure.SOURCES:
                    with self.subTest(name=name):
                        path = copy / name
                        original = path.read_bytes()
                        path.write_bytes(original.replace(b'macro_rules! collections', b'macro_rules! changed')
                                         if name == pure.PROJECTION else original + b'\n')
                        with self.assertRaisesRegex(RuntimeError, 'adapter review'):
                            pure.audit_source()
                        path.write_bytes(original)

    def test_rejects_redirect_or_changed_lease_in_staging(self):
        with tempfile.TemporaryDirectory() as directory:
            out = Path(directory)
            for name, data in pure.staged_sources('proof').items():
                path = out / name
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_bytes(data)
            pure.verify_stage(out, 'proof')
            path = out / pure.ADAPTER
            actual = path.read_bytes()
            for altered in (pure.staged_sources('redirect-negative')[pure.ADAPTER],
                            actual.replace(b'drop(plan.lease);', b'')):
                path.write_bytes(altered)
                with self.assertRaisesRegex(RuntimeError, 'Staged input changed'):
                    pure.verify_stage(out, 'proof')

    def test_registered_witnesses_and_counterexample(self):
        manifest = pure.audit_source()
        for suite, harnesses in pure.SUITES.items():
            inventory = kani.kani_obligations.required(pure.PREFIX + suite, harnesses, manifest=manifest)
            (name, obligations), = inventory.items()
            if suite == 'proof':
                covers = [o for o in obligations if o.category == 'cover']
                self.assertEqual(len(covers), 11)
                checks = [o.check() for o in obligations]
                kani.kani_obligations.validate(checks, obligations, name)
                for cover in covers:
                    missing = [c for c in checks if c != cover.check()]
                    with self.assertRaisesRegex(RuntimeError, 'required cover'):
                        kani.kani_obligations.validate(missing, obligations, name)
            else:
                marker, = obligations
                self.assertEqual(marker.description, ('"NEGATIVE_CONTROL_RECHAIN_REDIRECT"',))
                wrong_site = marker.check('Failure')
                wrong_site['location']['line'] = '1'
                with self.assertRaisesRegex(RuntimeError, 'required assertion'):
                    kani.kani_obligations.validate([wrong_site], obligations, name, negative=True)
