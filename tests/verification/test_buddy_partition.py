import unittest

import buddy_partition
import verus


def report(negative=False):
    names = set(buddy_partition.PROOFS) | {'live_at'}
    if negative:
        names.add('negative_reserved_alias')
    return {
        'verus': {'profile': 'release', 'version': verus.PIN['version'],
                  'commit': verus.PIN['revision'], 'platform': {'os': 'linux', 'arch': 'x86_64'},
                  'toolchain': verus.PIN['rust_toolchain']
                      + ' (overridden by environment variable RUSTUP_TOOLCHAIN)'},
        'verification-results': {'is-verifying-entire-crate': True, 'encountered-vir-error': False,
                                 'encountered-error': negative, 'success': not negative,
                                 'verified': buddy_partition.EXPECTED_OBLIGATIONS,
                                 'errors': int(negative)},
        'func-details': {'buddy_partition::' + name: {'failed_proof_notes': []} for name in names},
    }


class PartitionManifestTests(unittest.TestCase):
    def test_exact_entire_model_and_negative_pass(self):
        buddy_partition.validate_report(report(), 0, False)
        buddy_partition.validate_report(report(True), 1, True)

    def test_missing_history_or_nonempty_witness_rejects_despite_green_summary(self):
        for name in ('finite_history_partition', 'nonempty_history_exists', 'live_at'):
            value = report()
            del value['func-details']['buddy_partition::' + name]
            with self.assertRaises(RuntimeError):
                buddy_partition.validate_report(value, 0, False)

    def test_incomplete_or_noninteger_counter_rejects(self):
        for field, invalid in (('is-verifying-entire-crate', False), ('errors', False), ('verified', 16)):
            value = report()
            value['verification-results'][field] = invalid
            with self.assertRaises(RuntimeError):
                buddy_partition.validate_report(value, 0, False)

    def test_unrelated_failure_cannot_qualify_negative(self):
        value = report(True)
        value['verification-results']['errors'] = 2
        with self.assertRaises(RuntimeError):
            buddy_partition.validate_report(value, 1, True)

    def test_model_source_rejects_missing_theorem_and_unchecked_assumption(self):
        source = buddy_partition.PROOF.read_text()
        buddy_partition.audit_source(source)
        for changed in (source.replace('pub proof fn finite_history_partition(',
                                       'pub proof fn missing_history('), source + '\nassume(false);'):
            with self.assertRaises(RuntimeError):
                buddy_partition.audit_source(changed)


if __name__ == '__main__':
    unittest.main()
