"""Hylix map source selection and admission controls, without invoking Kani."""
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import hylix_map_laws as laws
import kani
import run_receipt
import source_kani
from rust_source import complete_item


class HylixMapLawTests(unittest.TestCase):
    def test_selects_complete_search_guard_and_codec_bodies(self):
        tree = laws.MAP.read_text()
        guards = laws.GUARDS.read_text()
        codec = laws.CODEC.read_text()
        sources = {
            tree[:tree.index('impl<K: Key<K>, V: HylixValue> Map<K, V>')]: (
                'fn header(', 'fn key_offset(', 'fn value_offset(', 'fn children_at(',
                'fn key_in(', 'fn value_in(', 'fn child_in(', 'fn search_in(',
                'fn locate_by(', 'fn locate_from(', 'pub fn get<Q:', 'pub fn get_mut<Q:'),
            guards: ("impl<'a, T: Codec> Edit<'a, T>", "impl<T: Codec> Drop for Edit<'_, T>"),
            codec: ('macro_rules! scalars', 'pub fn with_encoded<T: Codec, R>'),
        }
        for suite in ('proof', 'leaf'):
            stage = laws.stage(suite)['main.rs'].decode()
            for source, anchors in sources.items():
                for anchor in anchors:
                    self.assertEqual(stage.count(complete_item(source, anchor)), 1, (suite, anchor))

    def test_rejects_even_unselected_sdk_drift(self):
        read = Path.read_bytes
        for source in laws.SOURCES:
            with self.subTest(path=source), patch.object(
                    Path, 'read_bytes', lambda p: read(p) + (b'\n' if p == source else b'')):
                with self.assertRaisesRegex(RuntimeError, 'SDK source changed'):
                    laws.audit_source()

    def test_rejects_controls_substituted_for_registered_proof(self):
        proof = laws.stage('proof')
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp)
            main = path / 'main.rs'
            main.write_bytes(proof['main.rs'])
            run_receipt.verify_staged(path, source_kani.hashes(proof))
            for name in laws.NEGATIVE:
                base = laws.stage('leaf') if name == 'alias-negative' else proof
                main.write_bytes(laws.stage(name)['main.rs'])
                with self.subTest(control=name), self.assertRaisesRegex(RuntimeError, 'Staged input changed'):
                    run_receipt.verify_staged(path, source_kani.hashes(base))

    def test_all_assertions_and_witnesses_are_required(self):
        manifest = laws.audit_source()
        expected = {'all_ranks': (6, 3), 'point_edit': (9, 5), 'value_plane': (6, 1),
                    'leaf_update': (7, 3), 'partial_transfer': (7, 4),
                    'right_child': (1, 0), 'root_offset': (1, 0), 'no_extra_write': (1, 0)}
        positives = {}
        for suite, harnesses in laws.SUITES.items():
            inventory = kani.kani_obligations.required(
                f'{laws.COMPONENT}-{suite}', harnesses, manifest=manifest)
            for name, rows in inventory.items():
                self.assertEqual((len(rows), sum(o.category == 'cover' for o in rows)), expected[name])
                if suite in laws.NEGATIVE:
                    self.assertEqual(rows, positives[name])
                    label = kani.kani_obligations.normalized(json.dumps(laws.NEGATIVE[suite]))
                    marker, = (item for item in rows if item.description == label)
                    wrong_site = marker.check('Failure')
                    wrong_site['location']['line'] = '1'
                    checks = [wrong_site if o == marker else o.check() for o in rows]
                    with self.assertRaisesRegex(RuntimeError, 'required assertion'):
                        kani.kani_obligations.validate(checks, rows, name, negative=True)
                else:
                    positives[name] = rows
                    for missing in rows:
                        checks = [o.check() for o in rows if o != missing]
                        with self.assertRaisesRegex(RuntimeError, 'required ' + missing.category):
                            kani.kani_obligations.validate(checks, rows, name)
        self.assertEqual(set(positives), set(expected))
