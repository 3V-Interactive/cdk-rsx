"""Fail-closed checks for the native-to-model bridge, without a solver install."""
import itertools
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import induct
import owner_index as index


def examples():
    # Build witnesses independently of the observer and its SMT encoder.
    bits = ('false', 'true')
    slots = ('-', '0', '1', str(2**64 - 1))
    keys = ('0', slots[-1])
    for x, y, gate, key, amount, expected, bit in itertools.product(
            slots, slots, bits, keys, slots[1:], slots, bits):
        rows = [x, y]
        marks = [bits[v in slots[2:]] for v in rows]
        before = rows + marks
        i = keys.index(key)
        reason = 1 if gate == 'false' else 2 if rows[i] != expected else 3 if marks[i] != bit else 0
        if not reason:
            rows[i], marks[i] = amount, bits[amount != '0']
        yield ' '.join(['check', *before, gate, key, amount, expected, bit, str(reason), *rows, *marks])
    for name, row in index.CONTROLS.items():
        yield f'{name} {row}'


def report():
    goals = induct.cover_goals(index.COVERS)
    obligations = [(name, answer) for name, answer, _ in induct.obligations(goals, index.PLAN)]
    obligations.extend((f'path:{path}', 'sat') for path in index.PLAN.paths)
    return dict(status='inductive', importable=False, solver={},
                inputs=[dict(sha256=induct.digest(p.read_bytes())) for p in [*index.MODULES, index.MODEL]],
                results=[dict(name=k, expected=v, actual=v, passed=True, witness={}) for k, v in obligations])


class OwnerIndex(unittest.TestCase):
    def test_exact_native_domain_and_controls(self):
        rows = list(examples())
        checks, faults, counts = index.observations('\n'.join(rows).encode())
        self.assertEqual((len(checks), len(faults)), (1536, 2))
        self.assertEqual(counts, {'0': 96, '1': 768, '2': 576, '3': 96})
        for i, bad in [(0, rows[1]), (0, rows[0].replace('false', 'true', 1)),
                       (0, rows[0] + ' (check-sat)'), (0, rows[0][:-5] + '999'),
                       (-1, rows[-2]), (-1, rows[-1].replace('3 0', '0 0'))]:
            edited = rows.copy()
            edited[i] = bad
            with self.subTest(bad=bad), self.assertRaises(ValueError):
                index.observations('\n'.join(edited).encode())
        for incomplete in [rows[1:], rows[:-1]]:
            with self.assertRaisesRegex(ValueError, 'Incomplete'):
                index.observations('\n'.join(incomplete).encode())

    def test_missing_or_unproven_obligations_fail(self):
        index.validate(report())
        for i in range(len(index.OBLIGATIONS)):
            proof = report()
            proof['results'].pop(i)
            with self.assertRaisesRegex(ValueError, 'Incomplete'):
                index.validate(proof)
        for key, value in [('actual', 'unknown'), ('passed', False)]:
            proof = report()
            proof['results'][0][key] = value
            with self.assertRaisesRegex(ValueError, 'Invalid'):
                index.validate(proof)
        proof = report()
        del proof['results'][0]['witness']
        with self.assertRaisesRegex(ValueError, 'Invalid'):
            index.validate(proof)

    def test_no_unknown_mismatch_or_vacuous_negative_control_can_pass(self):
        with tempfile.TemporaryDirectory() as tmp, patch.object(induct, 'run', return_value=report()):
            path = Path(tmp) / 'observations.txt'
            path.write_text('\n'.join(examples()))
            for response in ['sat\nsat\nsat', 'unknown\nsat\nsat', 'unsat\nunsat\nsat',
                             'unsat\nsat\nunsat', 'unsat\nsat', 'unsat\nsat\nsat\nextra']:
                with self.subTest(response=response), patch.object(induct, 'solve', return_value=(response, {})):
                    with self.assertRaisesRegex(ValueError, 'disagree'):
                        index.check(path, Path(tmp))


if __name__ == '__main__':
    unittest.main()
