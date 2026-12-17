"""The installed principal and callback observations must match exact TLC values."""
import unittest

import ic_cycles as cycles


class CycleProof(unittest.TestCase):
    def setUp(self):
        self.log = '\n'.join(f'<<"CYCLES", "{step}", 10, 4, 6, "reply", TRUE, TRUE, FALSE>>'
                             for step in sorted(cycles.STEPS))
        self.expected = cycles.projections(self.log)
        self.rows = [dict(step=name, **row) for name, row in self.expected.items()]

    def test_inventory_and_units(self):
        files, cfg, _, _ = cycles.snapshot()
        self.assertIn('ICCycles.tla', files)
        self.assertIn('ResponseCredit', cfg)
        self.assertEqual(self.rows[0]['refunded'], 6_000_000_000)
        self.assertEqual(cycles.compare(self.expected, self.rows), 8)

    def test_incomplete_or_repeated_tlc_paths_do_not_pass(self):
        for log in (self.log.split('\n', 1)[1], self.log + '\n' + self.log,
                    self.log.replace('10, 4', '10, -1'), self.log.replace('reply"', 'new"')):
            with self.assertRaises(ValueError):
                cycles.projections(log)

    def test_no_shortcuts_in_the_pocketic_comparison(self):
        for rows in (self.rows[:-1], [self.rows[0]] * 8, None):
            with self.assertRaises(ValueError):
                cycles.compare(self.expected, rows)
        for key, bad in [('step', 'unknown'), ('kind', 'trap'), ('cleanup', 1),
                         ('suspended', True), ('callbackTrapped', False),
                         ('accepted', 0), ('refunded', 6e9), ('attached', 10)]:
            with self.subTest(key=key), self.assertRaises(ValueError):
                cycles.compare(self.expected, [dict(self.rows[0], **{key: bad}), *self.rows[1:]])
