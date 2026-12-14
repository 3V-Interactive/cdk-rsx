"""Small checks for matched layouts and the measurement schedule."""

from pathlib import Path
import tempfile
import unittest

import curve


class Curve(unittest.TestCase):
    def test_schedule(self):
        jobs = list(curve.schedule())
        self.assertEqual(jobs.pop(0), (0, 256))
        for s in range(curve.SETS):
            for n in curve.PAIRS:
                self.assertEqual([m for t, m in jobs if t == s and m in (n, n+1)],
                                 [n, n+1, n+1, n])
        self.assertEqual(list(curve.schedule(96))[1:5], [(0, 96), (0, 97), (0, 97), (0, 96)])

    def test_repeated_leaf(self):
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / "corpus"
            # Unique key/message pairs. Repeat the first leaf of key zero.
            data = bytearray(curve.SETS * 500 * curve.STRIDE)
            for i in range(curve.SETS * 500):
                offset = i * curve.STRIDE
                data[offset] = i % 13
                data[offset+36:offset+40] = data[offset+72:offset+76] = i.to_bytes(4, "little")
            path.write_bytes(data)
            self.assertEqual(curve.corpus(path), data)
            start = 13 * curve.STRIDE + 72
            data[start:start+4] = bytes(4)
            path.write_bytes(data)
            with self.assertRaises(ValueError):
                curve.corpus(path)

    def test_geometry(self):
        witness = dict(padded=[256, 256, 16384, 4096, 64, 512], memory_log=15,
                       stack_log=20, lanes=52, words=851968)
        level = dict(positions=65536, row_words=56, encoded=29360128,
                     keep="before-deep", recomputed=40922112)
        shape = witness | {"levels": [[65536, 56, 29360128]]}
        self.assertEqual(curve.cross_check(shape, witness, [level])["ntt"], [level])
        for key in witness:
            with self.subTest(field=key), self.assertRaises(ValueError):
                curve.cross_check(shape, witness | {key: None}, [level])
        for changed in ([], [level, level], [level | {"keep": "whole"}],
                        [level | {"positions": 0}], [level | {"row_words": 55}],
                        [level | {"encoded": 777}]):
            with self.subTest(levels=changed), self.assertRaises(ValueError):
                curve.cross_check(shape, witness, changed)
