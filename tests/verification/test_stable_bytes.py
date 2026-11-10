"""Source selection and source-obligation regressions for actual stable byte I/O."""
import copy
from pathlib import Path
import tempfile
import unittest

import kani
import stable_bytes as stable
from test_kani import report


class StableBytesTests(unittest.TestCase):
    def setUp(self):
        stable.register()

    def test_exact_complete_source_items_are_preserved(self):
        original = (kani.PLATFORM / 'wasm.rs').read_text()
        selected = stable.source_parts(original)
        for anchor in ('fn checked(offset:', 'pub struct StableMemory {',
                       'impl StableMemory {', 'unsafe impl Memory for StableMemory {'):
            self.assertIn(stable.item(original, anchor), selected)
        with tempfile.TemporaryDirectory() as folder:
            out = Path(folder)
            hashes = stable.stage(out, 'positive')
            self.assertEqual((out / 'stable_capacity.rs').read_bytes(),
                             (kani.PLATFORM / 'stable_capacity.rs').read_bytes())
            self.assertIn(selected, (out / 'adapter.rs').read_text())
            self.assertEqual(hashes, {name: kani.sha(out / name) for name in hashes})

    def test_missing_or_duplicate_source_anchor_rejected(self):
        original = (kani.PLATFORM / 'wasm.rs').read_text()
        for source in (original.replace('fn checked(offset:', 'fn another(offset:', 1),
                       original + '\n' + stable.item(original, 'fn checked(offset:')):
            with self.assertRaisesRegex(RuntimeError, 'not unique'):
                stable.source_parts(source)

    def test_every_required_cover_and_helper_assertion_must_be_present(self):
        key = 'stable-bytes-positive'
        original = report(key)
        for result_index, result in enumerate(original['verification_results']['results']):
            for check_index in range(len(result['checks'])):
                with self.subTest(harness=result['harness_id'], check=check_index):
                    value = copy.deepcopy(original)
                    value['verification_results']['results'][result_index]['checks'].pop(check_index)
                    with self.assertRaises(RuntimeError):
                        kani.validate_report(value, key, 0)

    def test_required_helper_unreachable_rejected(self):
        value = report('stable-bytes-positive')
        result = next(item for item in value['verification_results']['results']
                      if item['harness_id'].endswith('actual_read_window'))
        check = next(item for item in result['checks']
                     if item['location']['file'].endswith('byte_support.rs'))
        check['status'] = 'Unreachable'
        with self.assertRaises(RuntimeError):
            kani.validate_report(value, 'stable-bytes-positive', 0)

    def test_negative_requires_its_exact_neighbor_failure(self):
        key = 'stable-bytes-negative'
        value = report(key)
        kani.validate_report(value, key, 1)
        failed = next(check for item in value['verification_results']['results']
                      for check in item['checks'] if check['status'] == 'Failure')
        failed['description'] = 'some other assertion'
        with self.assertRaises(RuntimeError):
            kani.validate_report(value, key, 1)


if __name__ == '__main__':
    unittest.main()
