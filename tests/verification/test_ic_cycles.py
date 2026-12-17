"""The installed principal and callback observations must match exact TLC values."""
import unittest

import ic_cycles as cycles


class CycleProof(unittest.TestCase):
    def setUp(self):
        self.log = '\n'.join(f'<<"CYCLES", "{step}", 10, 4, 6, 10, "reply", TRUE, TRUE, FALSE>>'
                             for step in sorted(cycles.STEPS))
        self.log = self.log.replace('"deadline", 10, 4, 6, 10, "reply", TRUE, TRUE',
                                    '"deadline", 10, 4, 0, 10, "unknown", FALSE, FALSE')
        self.expected = cycles.projections(self.log)
        self.rows = [dict(step=name, **row) for name, row in self.expected.items()]
        self.deadline = next(row for row in self.rows if row['step'] == 'deadline')
        self.deadline.update(rejectCode=6, callerBefore=20_000_000_000,
                             callerAfter=15_999_999_900, callerCost=100)

    def test_inventory_and_units(self):
        files, cfg, _, _ = cycles.snapshot()
        self.assertIn('ICCycles.tla', files)
        self.assertIn('ResponseCredit', cfg)
        self.assertEqual(self.rows[0]['refunded'], 6_000_000_000)
        self.assertEqual(self.rows[0]['savedAvailable'], 10_000_000_000)
        self.assertEqual(cycles.compare(self.expected, self.rows), 12)

    def test_deadline_needs_a_zero_callback_refund_and_the_independent_balance_bound(self):
        for changes in (dict(refunded=6_000_000_000), dict(rejectCode=5), dict(callerCost=True),
                        dict(callerAfter=9_999_999_900, callerCost=6_000_000_100)):
            with self.subTest(changes=changes), self.assertRaisesRegex(ValueError, 'deadline'):
                rows = [dict(row, **changes) if row is self.deadline else row for row in self.rows]
                cycles.compare(self.expected, rows)

    def test_require_the_installed_response_window_and_silent_return(self):
        for step in ('afterReply', 'afterReject', 'noResponse'):
            with self.subTest(step=step), self.assertRaises(ValueError):
                cycles.projections(self.log.replace(step, 'missing'))
        observed = [dict(row) for row in self.rows]
        after = next(row for row in observed if row['step'] == 'afterReply')
        after.update(savedAvailable=0, accepted=0, refunded=after['attached'])
        with self.assertRaisesRegex(ValueError, 'afterReply'):
            cycles.compare(self.expected, observed)

    def test_incomplete_or_repeated_tlc_paths_do_not_pass(self):
        for log in (self.log.split('\n', 1)[1], self.log + '\n' + self.log,
                    self.log.replace('10, 4', '10, -1'), self.log.replace('reply"', 'new"')):
            with self.assertRaises(ValueError):
                cycles.projections(log)

    def test_no_shortcuts_in_the_pocketic_comparison(self):
        for rows in (self.rows[:-1], [self.rows[0]] * len(cycles.STEPS), None):
            with self.assertRaises(ValueError):
                cycles.compare(self.expected, rows)
        for key, bad in [('step', 'unknown'), ('kind', 'trap'), ('cleanup', 1),
                         ('suspended', True), ('callbackTrapped', False),
                         ('accepted', 0), ('refunded', 6e9), ('attached', 10), ('savedAvailable', 0)]:
            with self.subTest(key=key), self.assertRaises(ValueError):
                cycles.compare(self.expected, [dict(self.rows[0], **{key: bad}), *self.rows[1:]])
