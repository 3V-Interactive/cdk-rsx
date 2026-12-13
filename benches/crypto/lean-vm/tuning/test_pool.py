"""Small deterministic tests for scheduling, ordered delivery and trial checks."""

from concurrent.futures import ThreadPoolExecutor
from copy import deepcopy
from threading import Event
import unittest
from unittest.mock import patch

from compare_pool import check, quantile
import pool


class PoolTests(unittest.TestCase):
    def test_scaled_burst(self):
        plan, window = pool.schedule("burst", 2, 4, 201)
        self.assertEqual(window, 1_005_000)
        self.assertEqual([offset for offset, _ in plan], list(range(0, window, 50_250)))
        self.assertEqual([size for _, size in plan], [32] * 8 + [500] * 4 + [32] * 8)

    def test_out_of_order(self):
        # The first job waits for job three. Dispatch cannot depend on
        # delivery, and the second result must wait in the ordered sink.
        release = Event()

        def run(slot, scheme, records, epoch):
            begin = pool.now() - epoch
            if records == b"a" and not release.wait(5):
                raise TimeoutError("third job could not start")
            if records == b"c":
                release.set()
            return begin, pool.now() - epoch, dict(source_us=0, prove_us=0, upstream_verify_us=0,
                                                 verify_us=0), (b"claims", records)

        plan, window = pool.schedule("32", 2, 2, 2)
        report = dict(scheme="xmss", size="32", period_ms=2, offered=0, planned=4,
                      cpus=[[0], [1]], peak_rss_kib=0, window_us=window, rows=[])
        with patch.object(pool, "execute", run), patch.object(pool, "stats", return_value=(0, 0, 0)):
            with ThreadPoolExecutor(max_workers=2) as executor:
                pool.drive([0, 1], plan, {32: [b"a", b"b", b"c"]}, report, executor)
        rows = report["rows"]
        report.update(status="ok", unresolved=0, completed=4,
                      delivered_in_window=sum(row["delivered_us"] <= window for row in rows))
        self.assertEqual([row["raw_sha256"] for row in rows], list(map(pool.digest, [b"a", b"b", b"c", b"a"])))
        self.assertGreater(rows[1]["hold_us"], 0)
        self.assertEqual(rows[1]["slot"], rows[2]["slot"])
        proofs = {}
        check(report, proofs)
        for key, value in (("completed", 3), ("unresolved", 1), ("status", "failed")):
            with self.assertRaises(ValueError):
                check(report | {key: value}, proofs)
        for key in ("arrival_us", "latency_us", "delivered_us", "proof_sha256", "raw_sha256"):
            changed = deepcopy(report)
            changed["rows"][2][key] = -1
            with self.assertRaises(ValueError):
                check(changed, proofs)

    def test_nearest_rank(self):
        rows = [dict(queue_us=i * 1000) for i in range(20, 0, -1)]
        self.assertEqual(quantile(rows, "queue", 50), 10)
        self.assertEqual(quantile(rows, "queue", 95), 19)


if __name__ == "__main__":
    unittest.main()
