"""Small deterministic tests for input replay and phase accounting."""
from hashlib import sha256
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

from compare_pool import recheck_corpus
from phases import stages


class EvidenceTests(unittest.TestCase):
    def test_exact_exclusive_totals(self):
        def span(path, wall, own):
            return dict(path=path, calls=1, wall_ns=wall, exclusive_wall_ns=own,
                        cpu_ns=wall * 4, exclusive_cpu_ns=own * 4)
        sample = dict(count=32, spans=[span(["Prove"], 10, 4), span(["Prove", "Commit"], 6, 1),
                                       span(["Prove", "Commit", "NTT"], 5, 5)])
        self.assertEqual(stages(sample, 32), sample["spans"])
        with self.assertRaises(ValueError):
            stages(sample, 33)
        sample["spans"][0]["exclusive_cpu_ns"] += 1
        with self.assertRaisesRegex(ValueError, "reconciliation"):
            stages(sample, 32)

    def test_same_xmss_leaf_in_different_corpora(self):
        seen = set()
        with TemporaryDirectory() as tmp:
            for index in range(2):
                path = Path(tmp) / str(index)
                data = bytes(36) + bytes([index]) * 36 + bytes(1894)
                path.write_bytes(data)
                stamp = sha256(data).hexdigest()
                claims = bytes([1]) + bytes(7) + data[:72] + bytes(9)
                row = dict(offset=0, size=1, raw_sha256=stamp, claims_sha256=sha256(claims).hexdigest())
                report = dict(scheme="xmss", corpus_records=1, corpus_sha256=stamp, rows=[], warmup_rows=[row])
                if index == 0:
                    recheck_corpus(report, {stamp: path}, seen)
                    row["claims_sha256"] = "0" * 64
                    with self.assertRaisesRegex(ValueError, "claim set"):
                        recheck_corpus(report, {stamp: path}, set())
                else:
                    with self.assertRaisesRegex(ValueError, "repeated XMSS leaf"):
                        recheck_corpus(report, {stamp: path}, seen)
