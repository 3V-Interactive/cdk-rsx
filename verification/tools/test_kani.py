#!/usr/bin/env python3
"""Fail-closed result validation; no verifier installation or solver run needed."""
import copy
import unittest

import kani


CONTRACT_HARNESSES = (
    'transient::proofs::prove_span_contract',
    'transient::proofs::span_contract_composes_into_placement',
)
NEGATIVE_HARNESS = 'transient::proofs::negative_exact_size_class'


def check(category='assertion', status='Success', description='required assertion'):
    return {'category': category, 'status': status, 'description': description}


def report(negative=False):
    names = (NEGATIVE_HARNESS,) if negative else CONTRACT_HARNESSES
    results = [
        {'harness_id': name, 'status': 'Failure' if negative else 'Success',
         'checks': [check(status='Failure', description='"NEGATIVE_CONTROL_EXACT_STRIDE"')]
         if negative else [check(), check('cover', 'Satisfied', 'reachable valid input')]}
        for name in names
    ]
    return {
        'tools': {'kani': kani.PIN['version'], 'rustc': kani.PIN['rustc_version'],
                  'cbmc': kani.PIN['cbmc_version'] + ' (test fixture)'},
        'metadata': {'target': kani.PIN['target']},
        'verification_results': {
            'summary': {'status': 'completed', 'executed': len(names),
                        'total_harnesses': len(names), 'successful': 0 if negative else len(names),
                        'failed': len(names) if negative else 0},
            'results': results,
        },
    }


class ReportValidationTests(unittest.TestCase):
    def reject(self, value, suite='contracts', exit_code=0):
        with self.assertRaises(RuntimeError):
            kani.validate_report(value, suite, exit_code)

    def test_successful_checked_contract_and_caller(self):
        value = report()
        self.assertEqual(kani.validate_report(value, 'contracts', 0),
                         value['verification_results']['summary'])

    def test_expected_negative_counterexample(self):
        value = report(negative=True)
        self.assertEqual(kani.validate_report(value, 'negative', 1),
                         value['verification_results']['summary'])

    def test_equality_suite_requires_both_producers(self):
        value = report()
        for result, name in zip(value['verification_results']['results'],
                                sorted(kani.EXPECTED_HARNESSES['equality'])):
            result['harness_id'] = name
        kani.validate_report(value, 'equality', 0)
        value['verification_results']['results'].pop()
        self.reject(value, 'equality')

    def test_equality_negative_requires_its_own_assertion(self):
        value = report(negative=True)
        result = value['verification_results']['results'][0]
        result['harness_id'] = next(iter(kani.EXPECTED_HARNESSES['equality-negative']))
        self.reject(value, 'equality-negative', 1)
        result['checks'][0]['description'] = kani.NEGATIVE_CONTROLS['equality-negative']
        kani.validate_report(value, 'equality-negative', 1)

    def test_buddy_checkpoint_requires_every_primitive(self):
        names = sorted(kani.EXPECTED_HARNESSES['buddy'])
        value = report()
        template = value['verification_results']['results'][0]
        value['verification_results']['results'] = [
            dict(copy.deepcopy(template), harness_id=name) for name in names
        ]
        value['verification_results']['summary'].update(
            executed=len(names), total_harnesses=len(names), successful=len(names))
        kani.validate_report(value, 'buddy', 0)
        value['verification_results']['results'].pop()
        self.reject(value, 'buddy')

    def test_buddy_bins_checkpoint_requires_complete_producer_set(self):
        names = sorted(kani.EXPECTED_HARNESSES['buddy-bins'])
        value = report()
        template = value['verification_results']['results'][0]
        value['verification_results']['results'] = [
            dict(copy.deepcopy(template), harness_id=name) for name in names
        ]
        value['verification_results']['summary'].update(
            executed=len(names), total_harnesses=len(names), successful=len(names))
        kani.validate_report(value, 'buddy-bins', 0)
        value['verification_results']['results'].pop()
        self.reject(value, 'buddy-bins')

    def test_bin_negative_requires_its_designated_predecessor_failure(self):
        value = report(negative=True)
        result = value['verification_results']['results'][0]
        result['harness_id'] = next(iter(kani.EXPECTED_HARNESSES['buddy-bins-negative']))
        self.reject(value, 'buddy-bins-negative', 1)
        result['checks'][0]['description'] = kani.NEGATIVE_CONTROLS['buddy-bins-negative']
        kani.validate_report(value, 'buddy-bins-negative', 1)

    def test_buddy_split_requires_both_effect_and_conservation_harnesses(self):
        value = report()
        for result, name in zip(value['verification_results']['results'],
                                sorted(kani.EXPECTED_HARNESSES['buddy-split'])):
            result['harness_id'] = name
        kani.validate_report(value, 'buddy-split', 0)
        value['verification_results']['results'].pop()
        self.reject(value, 'buddy-split')

    def test_split_negative_requires_its_designated_free_cell_failure(self):
        value = report(negative=True)
        result = value['verification_results']['results'][0]
        result['harness_id'] = next(iter(kani.EXPECTED_HARNESSES['buddy-split-negative']))
        self.reject(value, 'buddy-split-negative', 1)
        result['checks'][0]['description'] = kani.NEGATIVE_CONTROLS['buddy-split-negative']
        kani.validate_report(value, 'buddy-split-negative', 1)
    def test_slab_links_require_both_policies_and_each_operation(self):
        names = sorted(kani.EXPECTED_HARNESSES['slab-links'])
        value = report()
        template = value['verification_results']['results'][0]
        value['verification_results']['results'] = [
            dict(copy.deepcopy(template), harness_id=name) for name in names
        ]
        value['verification_results']['summary'].update(
            executed=len(names), total_harnesses=len(names), successful=len(names))
        kani.validate_report(value, 'slab-links', 0)
        value['verification_results']['results'].pop()
        self.reject(value, 'slab-links')

    def test_slab_negative_requires_its_designated_predecessor_failure(self):
        value = report(negative=True)
        result = value['verification_results']['results'][0]
        result['harness_id'] = next(iter(kani.EXPECTED_HARNESSES['slab-links-negative']))
        self.reject(value, 'slab-links-negative', 1)
        result['checks'][0]['description'] = kani.NEGATIVE_CONTROLS['slab-links-negative']
        kani.validate_report(value, 'slab-links-negative', 1)

    def test_buddy_coalesce_research_rejects_incomplete_effect_and_conservation(self):
        value = report()
        for result, name in zip(value['verification_results']['results'],
                                sorted(kani.EXPECTED_HARNESSES['buddy-coalesce-research'])):
            result['harness_id'] = name
        kani.validate_report(value, 'buddy-coalesce-research', 0)
        value['verification_results']['results'].pop()
        self.reject(value, 'buddy-coalesce-research')

    def test_coalesce_negative_requires_its_designated_leaf_failure(self):
        value = report(negative=True)
        result = value['verification_results']['results'][0]
        result['harness_id'] = next(iter(kani.EXPECTED_HARNESSES['buddy-coalesce-negative']))
        self.reject(value, 'buddy-coalesce-negative', 1)
        result['checks'][0]['description'] = kani.NEGATIVE_CONTROLS['buddy-coalesce-negative']
        kani.validate_report(value, 'buddy-coalesce-negative', 1)
    def test_slab_slots_require_both_heap_transitions(self):
        names = sorted(kani.EXPECTED_HARNESSES['slab-slots'])
        value = report()
        template = value['verification_results']['results'][0]
        value['verification_results']['results'] = [
            dict(copy.deepcopy(template), harness_id=name) for name in names
        ]
        value['verification_results']['summary'].update(
            executed=len(names), total_harnesses=len(names), successful=len(names))
        kani.validate_report(value, 'slab-slots', 0)
        value['verification_results']['results'].pop()
        self.reject(value, 'slab-slots')

    def test_slab_slot_negative_requires_its_designated_slot_failure(self):
        value = report(negative=True)
        result = value['verification_results']['results'][0]
        result['harness_id'] = next(iter(kani.EXPECTED_HARNESSES['slab-slots-negative']))
        self.reject(value, 'slab-slots-negative', 1)
        result['checks'][0]['description'] = kani.NEGATIVE_CONTROLS['slab-slots-negative']
        kani.validate_report(value, 'slab-slots-negative', 1)

    def test_missing_harness_despite_success_summary(self):
        value = report()
        value['verification_results']['results'].pop()
        self.reject(value)

    def test_missing_all_results_despite_success_summary(self):
        value = report()
        value['verification_results']['results'] = []
        self.reject(value)

    def test_unexpected_harness_with_same_count(self):
        value = report()
        value['verification_results']['results'][0]['harness_id'] = 'unrelated::proof'
        self.reject(value)

    def test_duplicate_harness_with_same_count(self):
        value = report()
        value['verification_results']['results'][1] = copy.deepcopy(
            value['verification_results']['results'][0])
        self.reject(value)

    def test_empty_property_list(self):
        value = report()
        value['verification_results']['results'][0]['checks'] = []
        self.reject(value)

    def test_harness_timeout_or_unknown_status_despite_success_summary(self):
        for status in ('Timeout', 'Undetermined', 'Unknown', 'Failure'):
            with self.subTest(status=status):
                value = report()
                value['verification_results']['results'][0]['status'] = status
                self.reject(value)

    def test_noncompletion_despite_success_counts(self):
        value = report()
        value['verification_results']['summary']['status'] = 'timed_out'
        self.reject(value)

    def test_every_required_cover_must_be_satisfied(self):
        for status in ('Unreachable', 'Unsatisfiable', 'Unknown', 'Success'):
            with self.subTest(status=status):
                value = report()
                value['verification_results']['results'][0]['checks'][1]['status'] = status
                self.reject(value)

    def test_unreachable_ordinary_library_check_is_allowed(self):
        value = report()
        value['verification_results']['results'][0]['checks'].append(
            check('pointer_dereference', 'Unreachable', 'unreachable library branch'))
        kani.validate_report(value, 'contracts', 0)

    def test_harness_needs_a_reachable_successful_assertion(self):
        value = report()
        value['verification_results']['results'][0]['checks'][0]['status'] = 'Unreachable'
        self.reject(value)

    def test_ordinary_check_cannot_use_cover_status(self):
        value = report()
        value['verification_results']['results'][0]['checks'][0]['status'] = 'Satisfied'
        self.reject(value)

    def test_unknown_or_failed_property_status(self):
        for status in ('Unknown', 'Undetermined', 'Error', 'Failure'):
            with self.subTest(status=status):
                value = report()
                value['verification_results']['results'][0]['checks'].append(
                    check('pointer_dereference', status))
                self.reject(value)

    def test_positive_suite_process_failure(self):
        self.reject(report(), exit_code=1)

    def test_inconsistent_success_summary(self):
        value = report()
        value['verification_results']['summary']['failed'] = 1
        self.reject(value)

    def test_negative_timeout_without_designated_assertion(self):
        value = report(negative=True)
        value['verification_results']['results'][0]['checks'] = [check()]
        self.reject(value, 'negative', 1)

    def test_negative_wrong_assertion_failure(self):
        value = report(negative=True)
        value['verification_results']['results'][0]['checks'][0]['description'] = 'layout unwrap'
        self.reject(value, 'negative', 1)

    def test_negative_wrong_failure_category(self):
        value = report(negative=True)
        value['verification_results']['results'][0]['checks'][0]['category'] = 'unwind'
        self.reject(value, 'negative', 1)

    def test_negative_marker_substring_is_not_the_designated_assertion(self):
        value = report(negative=True)
        value['verification_results']['results'][0]['checks'][0]['description'] += ' unrelated'
        self.reject(value, 'negative', 1)

    def test_negative_additional_failure(self):
        value = report(negative=True)
        value['verification_results']['results'][0]['checks'].append(
            check('pointer_dereference', 'Failure', 'out of bounds'))
        self.reject(value, 'negative', 1)

    def test_negative_unknown_property_status(self):
        value = report(negative=True)
        value['verification_results']['results'][0]['checks'].append(
            check('pointer_dereference', 'Unknown'))
        self.reject(value, 'negative', 1)

    def test_negative_signal_termination_is_not_an_expected_failure(self):
        self.reject(report(negative=True), 'negative', -9)

    def test_negative_summary_must_report_its_failed_harness(self):
        value = report(negative=True)
        value['verification_results']['summary'].update(successful=1, failed=0)
        self.reject(value, 'negative', 1)


if __name__ == '__main__':
    unittest.main()
