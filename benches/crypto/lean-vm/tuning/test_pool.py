"""Small deterministic tests for scheduling, ordered delivery and trial checks."""

from concurrent.futures import ThreadPoolExecutor
from contextlib import ExitStack, redirect_stdout
from copy import deepcopy
import io
import json
from pathlib import Path
from tempfile import TemporaryDirectory, TemporaryFile
from threading import Event
import unittest
from unittest.mock import Mock, patch

from compare_pool import IDENTITY, OUTPUT, check, check_rate, paired, quantile, summary
import pool
import pool_rate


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


class RateTests(unittest.TestCase):
    def test_exact_schedule_and_tail(self):
        plan, window = pool_rate.schedule("256", 875, 2, None, 600)
        self.assertEqual(len(plan), 2051)
        self.assertEqual(window, 600_000_000)
        self.assertEqual(plan[-1], ((2051 * 256 - 1) * 1_000_000 // 875, 256))
        self.assertLess(plan[-2][0], window)
        self.assertGreater(plan[-1][0], window)
        for n in range(1, 501):
            plan, window = pool_rate.schedule(str(n), 875, 3, 5, None)
            self.assertEqual([due for due, _ in plan], [(i * n - 1) * 1_000_000 // 875 for i in range(1, 6)])
            self.assertEqual(window, (5 * n * 1_000_000 + 874) // 875)
        for args in (("0", 1, 1, 1, None), ("501", 1, 1, 1, None), ("burst", 1, 2, None, 1),
                     ("10", 0, 1, 1, None), ("1", 1, 1, None, None), ("2", 1, 1, 2, 1)):
            with self.assertRaises(ValueError):
                pool_rate.schedule(*args)

    def test_rate_burst(self):
        plan, window = pool_rate.schedule("burst", 875, 3, 2, None)
        self.assertEqual([n for _, n in plan], [32, 32, 500, 500, 500, 32, 32])
        self.assertEqual(plan[3][0], (64 + 1000 - 1) * 1_000_000 // 875)
        self.assertEqual(window, (1628 * 1_000_000 + 874) // 875)

    def test_two_bursts_on_one_live_worker(self):
        def execute(worker, scheme, records, epoch):
            n = len(records) // 1966
            begin = pool.now() - epoch
            phases = dict(source_us=0, prove_us=0, upstream_verify_us=0, verify_us=0,
                          claim_bytes=17 + 72 * n, proof_bytes=512, cycles=10, memory=10, heights=[1] * 6)
            reply = bytes(phases["claim_bytes"]), bytes(512)
            return begin, pool.now() - epoch, phases, reply

        with TemporaryDirectory() as tmp, ExitStack() as stack:
            group = Path(tmp)
            for key, value in (("memory.current", "100"), ("memory.peak", "200"), ("cpu.stat", "usage_usec 10")):
                (group / key).write_text(value)
            corpus = group / "signed"
            with corpus.open("wb") as out:
                for i in range(1128):
                    out.write(i.to_bytes(4, "little") + bytes(1962))
            worker = Mock(stdin=io.BytesIO(), stdout=io.BytesIO(), stderr=io.BytesIO())
            worker.wait.return_value = worker.poll.return_value = 0
            argv = ["pool.py", __file__, __file__, str(corpus), "--size", "burst", "--groups", "1",
                    "--bursts", "2", "--processes", "1", "--threads", "1", "--rate", "50000",
                    "--warmup", "0", "--budget-mib", "10240", "--policy", "compact"]
            stack.enter_context(patch.object(pool.sys, "argv", argv))
            for name, result in (("placement", [[0]]), ("memory_group", group), ("ready", {}),
                                 ("stats", (20, 1, 0)), ("start", worker)):
                stack.enter_context(patch.object(pool, name, return_value=result))
            stack.enter_context(patch.object(pool, "execute", execute))
            with redirect_stdout(io.StringIO()) as out:
                pool.main()
            pool.start.assert_called_once()
            r = json.loads(out.getvalue())
        check_rate(r, r["worker_sha256"], {})
        self.assertEqual([row["size"] for row in r["rows"]], [32, 500, 32] * 2)
        self.assertEqual(summary("test", r)["burst_rss_change_mib"], 0)
        r["burst_samples"].pop()
        with self.assertRaises(ValueError):
            check_rate(r, r["worker_sha256"], {})

    def test_core_partition_and_limits(self):
        with patch.object(pool.os, "sched_getaffinity", return_value=set(range(12))), \
             patch.object(Path, "read_text", lambda path: str(path)):
            self.assertEqual(pool.placement(3, 4), [list(range(i, i + 4)) for i in (0, 4, 8)])
            with self.assertRaises(ValueError):
                pool.placement(2, 4)
            with patch.object(Path, "read_text", return_value="0,32"):
                with self.assertRaises(ValueError):
                    pool.placement(3, 4)
        for limit, swap in (("max", "0"), (str(10240 * 2**20), "max")):
            with patch.object(Path, "read_text", side_effect=["0::/test", limit, swap]):
                with self.assertRaises(ValueError):
                    pool.memory_group(10240, True)

    def test_record_clock_and_offset(self):
        plan, window = pool_rate.schedule("2", 10, 1, 2, None)
        report = dict(scheme="xmss", rate=10, offered=0, warmup=1, offset=1, window_us=window)
        with TemporaryFile() as f:
            records = [bytes([i]) * 76 for i in range(7)]
            f.write(b"".join(records))
            f.seek(0)
            stream = pool_rate.Arrivals(f, 76, plan, report)
            self.assertEqual(f.read(152), records[1] + records[2])
            self.assertEqual(stream.advance(0, lambda: 700), 100_000)
            self.assertEqual(report["offered"], 0)
            self.assertEqual(stream.advance(100_000, lambda: 100_300), 200_000)
            self.assertEqual(stream.ready[0]["formation_us"], 99_600)
            self.assertEqual(stream.ready[0]["arrival_lag_max_us"], 700)
            self.assertEqual(stream.records(0), records[3] + records[4])
            self.assertIsNone(stream.advance(320_000, lambda: 320_010))
            self.assertEqual(stream.records(1), records[5] + records[6])
            self.assertEqual(report["next_offset"], 7)
            self.assertEqual(report["arrived"], 4)

    def test_reject_short_partial_and_reused_leaves(self):
        plan, _ = pool_rate.schedule("1", 1, 1, 1, None)
        a = bytes(76)
        for data in (a, a * 2 + b"x", a + a[:36] + bytes([1]) * 36 + a[72:]):
            with TemporaryFile() as f, self.assertRaises(ValueError):
                f.write(data)
                f.seek(0)
                pool_rate.Arrivals(f, 76, plan, dict(scheme="xmss", offset=0, warmup=1, rate=1))

    def test_arrivals_continue_with_no_idle_workers(self):
        plan, window = pool_rate.schedule("2", 1000, 1, 4, None)
        report = dict(scheme="xmss", rate=1000, offset=0, warmup=0, rows=[], offered=0,
                      peak_rss_kib=0, window_us=window)
        all_offered = Event()

        def run(slot, scheme, records, epoch):
            begin = pool.now() - epoch
            if not all_offered.wait(timeout=2):
                raise TimeoutError("dispatch backpressured the producer")
            return begin, pool.now() - epoch, {}, (b"claims", records)

        with TemporaryFile() as f, ThreadPoolExecutor(max_workers=1) as executor:
            f.write(b"".join(bytes([i]) * 76 for i in range(8)))
            f.seek(0)
            stream = pool_rate.Arrivals(f, 76, plan, report)
            advance = stream.advance

            def observe(t, clock):
                wake = advance(t, clock)
                if wake is None:
                    all_offered.set()
                return wake

            with patch.object(stream, "advance", observe), patch.object(pool, "execute", run), \
                 patch.object(pool, "stats", return_value=(0, 0, 0)):
                pool.drive([0], plan, stream, report, executor)
        self.assertEqual([r["offset"] for r in report["rows"]], [0, 2, 4, 6])
        self.assertGreaterEqual(report["rows"][0]["delivered_us"], report["rows"][-1]["formed_us"])

    def test_queue_trend_excludes_drain_and_allows_out_of_order_starts(self):
        rows = [dict(arrival_us=i * 1_000_000, queue_us=30_000_000) for i in range(20)]
        rows[1]["queue_us"] = 0
        bins, trend = pool_rate.queue_profile(rows, 20_000_000)
        self.assertEqual(len(bins), 2)
        self.assertEqual(bins[1]["end_depth"], 19)
        self.assertEqual(bins[1]["end_age_us"], 20_000_000)
        self.assertGreater(trend["depth_per_s"], 0)
        self.assertGreater(trend["age_us_per_s"], 0)


def receipt():
    """Deterministic three-group trace with one disjoint warmup and a nonzero drain."""
    def output(index, offset):
        hashes = {k: pool.digest(f"{k}-{offset}".encode()) for k in OUTPUT[:3]}
        return dict(index=index, offset=offset, slot=0, size=2, claim_bytes=161, proof_bytes=512,
                    cycles=500, memory=100, heights=[1, 3, 5, 7, 9, 15], source_us=10, prove_us=35_000,
                    upstream_verify_us=500, verify_us=250, service_us=110_000, **hashes)

    rows = []
    for i in range(3):
        base = 200_000 * i
        rows.append(dict(**output(i, 6 + 2 * i), arrival_us=base + 100_000, first_us=base + 150,
                         formed_us=base + 100_300, formation_us=100_150, arrival_lag_max_us=300,
                         queue_us=1_000, hold_us=500, latency_us=111_500, first_latency_us=211_350,
                         delivered_us=base + 211_500))
    bins, trend = pool_rate.queue_profile(rows, 600_000)
    return dict(scheme="xmss", size="2", period_ms=None, policy="retain", budget_mib=10240,
                swap_max_bytes=0, worker_sha256="a" * 64, guest_sha256="b" * 64, corpus_sha256="c" * 64,
                rows=rows, offered=3, completed=3, planned=3, unresolved=0, status="ok", clean_shutdown=True,
                timeouts=0, rate=10, processes=1, threads=2, groups=3, seconds=None, warmup=1, offset=4,
                corpus_records=100, next_offset=12, arrived_in_window=6, arrived=6, warmup_rows=[output(0, 4)],
                cpus=[[0, 1]], window_us=600_000, setup=[dict(guest_us=100, prepare_us=200, setup_us=300)],
                cold_us=400, ready_rss_kib=18, peak_rss_kib=32, setup_cpu_s=0.1, warmup_us=120_000,
                warmup_rss_kib=25, warmup_cpu_s=0.15, group_cpu_s=0.6, drain_bytes=51200, drain_rss_kib=26,
                idle_rss_kib=24, work_cpu_s=0.48, work_minflt=20, idle_bytes=48000, release_us=100,
                delivered_in_window=2, drain_us=11_500, cgroup_peak_bytes=65536, after_release_bytes=1024,
                group_cpu_ms_per_sig=100, worker_cpu_ms_per_sig=80, scheduled_in_window=3,
                formed_in_window=3, delivered_sig_in_window=4, queue_bins=bins, queue_trend=trend)


class PairTests(unittest.TestCase):
    def setUp(self):
        tmp = TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.arms = [("base", "a" * 64, Path(tmp.name) / "base"),
                     ("candidate", "d" * 64, Path(tmp.name) / "candidate")]
        for _, worker, directory in self.arms:
            directory.mkdir()
            self.path = directory / "trial.json"
            self.report = receipt() | dict(worker_sha256=worker)
            self.path.write_text(json.dumps(self.report))

    def reject(self, report):
        self.path.write_text(json.dumps(report))
        with self.assertRaises(ValueError):
            list(paired(self.arms))

    def test_paired_workers_and_summary(self):
        base, candidate = paired(self.arms)
        self.assertNotEqual(base["worker_sha256"], candidate["worker_sha256"])
        self.assertEqual(candidate["cores"], 2)
        self.assertEqual(candidate["proof_bytes"], 1536)
        self.assertEqual(candidate["first_latency_p99_ms"], 211.35)
        self.assertEqual(candidate["formation_p50_ms"], 100.15)
        self.assertEqual(candidate["latency_max_ms"], 111.5)
        self.assertEqual(candidate["in_window"], 2)
        self.assertEqual(candidate["drain_ms"], 11.5)

    def test_every_identity_and_accounting_field(self):
        changes = dict(scheme="sphincs", size="3", policy="default", rate=12, groups=2, seconds=1,
                       period_ms=200, window_us=400_000, processes=2, threads=3, cpus=[[2, 3]], bursts=2,
                       budget_mib=20480, swap_max_bytes=100, guest_sha256="1" * 64,
                       corpus_sha256="2" * 64, corpus_records=101, offset=1, next_offset=14, warmup=0)
        self.assertEqual(set(changes), set(IDENTITY))
        changes.update(worker_sha256="a" * 64, status="failed", timeouts=1, clean_shutdown=False,
                       planned=4, offered=1, completed=2, unresolved=1, arrived=5, delivered_in_window=1,
                       arrived_in_window=4, scheduled_in_window=2, formed_in_window=2,
                       delivered_sig_in_window=2, drain_us=0, group_cpu_ms_per_sig=10,
                       worker_cpu_ms_per_sig=99, queue_bins=[], queue_trend={}, release_us=-1,
                       warmup_rows=[], rows=self.report["rows"][1:])
        for key, value in changes.items():
            with self.subTest(field=key):
                self.reject(self.report | {key: value})

    def test_every_output_including_warmup(self):
        changes = dict(raw_sha256="3" * 64, claims_sha256="4" * 64, proof_sha256="5" * 64,
                       claim_bytes=162, proof_bytes=520, cycles=501, memory=120, heights=[1] * 6)
        self.assertEqual(set(changes), set(OUTPUT))
        for section in ("rows", "warmup_rows"):
            for key, value in changes.items():
                with self.subTest(section=section, field=key):
                    changed = deepcopy(self.report)
                    changed[section][0][key] = value
                    self.reject(changed)

    def test_delivery_and_schedule(self):
        for key in ("index", "size", "slot", "offset", "arrival_us", "first_us", "formed_us",
                    "formation_us", "arrival_lag_max_us", "queue_us", "service_us", "hold_us",
                    "delivered_us", "latency_us", "first_latency_us", "prove_us"):
            with self.subTest(field=key):
                changed = deepcopy(self.report)
                changed["rows"][1][key] = -1
                self.reject(changed)
        self.reject(self.report | dict(rows=list(reversed(self.report["rows"]))))
        self.reject({k: v for k, v in self.report.items() if k != "clean_shutdown"})

    def test_missing_files_and_overlap_across_trials(self):
        for _, _, directory in self.arms:
            (directory / "repeat.json").write_text((directory / "trial.json").read_text())
        self.assertEqual(len(list(paired(self.arms))), 4)
        with self.assertRaisesRegex(ValueError, "overlapping"):
            list(paired(self.arms, disjoint=True))
        self.path.unlink()
        with self.assertRaisesRegex(ValueError, "unmatched"):
            list(paired(self.arms))


if __name__ == "__main__":
    unittest.main()
