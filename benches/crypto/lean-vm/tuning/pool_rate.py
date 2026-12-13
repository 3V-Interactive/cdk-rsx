"""Fixed-rate signed-record arrivals and queue measurements for pool.py."""

from bisect import bisect_right
from hashlib import file_digest, sha256
import os
from statistics import mean


def schedule(size, rate, processes, groups, seconds, bursts=1):
    """Integer microseconds from the first signature, without accumulated rounding."""
    if not 1 <= rate <= 1_000_000 or (seconds is None) == (groups is None):
        raise ValueError("use a positive rate up to 1M/s and either --groups or --seconds")
    if bursts < 1 or (bursts != 1 and size != "burst"):
        raise ValueError("use a positive --bursts count with --size burst")
    if size == "burst":
        if groups is None or groups <= 0:
            raise ValueError("burst requires --groups per small segment")
        sizes = ([32] * groups + [500] * processes + [32] * groups) * bursts
    else:
        n = int(size)
        if not 1 <= n <= 500:
            raise ValueError("expected 1 to 500 records per proof")
        if seconds is not None:
            groups = (seconds * rate + n - 1) // n
        if groups <= 0:
            raise ValueError("empty trial")
        sizes = [n] * groups
    total = 0
    plan = []
    for n in sizes:
        total += n
        plan.append(((total - 1) * 1_000_000 // rate, n))
    # Finish a partially formed final group after the requested cutoff.
    window = seconds * 1_000_000 if seconds else (total * 1_000_000 + rate - 1) // rate
    return plan, window


def read_exact(source, length):
    data = source.read(length)
    if len(data) != length:
        raise ValueError("short signed corpus")
    return data


class Arrivals:
    """Meter actual records even under overload. Pending jobs retain no payload."""

    def __init__(self, source, stride, plan, report):
        self.source = source
        self.stride = stride
        self.plan = plan
        self.report = report
        self.rate = report["rate"]
        self.ready = []
        self.count = 0
        self.partial = 0
        self.next_us = 0
        self.warm_size = plan[0][1]
        offset = report["offset"]
        warm = report["warmup"]
        total = warm * self.warm_size + sum(n for _, n in plan)
        length = os.fstat(source.fileno()).st_size
        if length % stride or length // stride < offset + total:
            raise ValueError(f"need at least {offset + total} complete signed records")
        report.update(corpus_sha256=file_digest(source, "sha256").hexdigest(),
                      corpus_records=length // stride, next_offset=offset + total,
                      arrived_in_window=0, arrived=0, warmup_rows=[])
        # Verify freshness before startup. Keep identities only during this pass.
        source.seek(offset * stride)
        seen = set()
        xmss = report["scheme"] == "xmss"
        for _ in range(total):
            row = read_exact(source, stride)
            # XMSS uses the first four signature bytes for the little-endian leaf.
            key = row[:36] + row[72:76] if xmss else row[:72]
            if key in seen:
                raise ValueError("repeated XMSS leaf or stateless claim in trial slice")
            seen.add(key)
        source.seek(offset * stride)

    def advance(self, current, clock):
        """Return the next absolute wake-up, independently of dispatch capacity."""
        report = self.report
        while len(self.ready) < len(self.plan) and self.next_us <= current:
            if not self.partial:
                self.hasher = sha256()
                self.offset = report["offset"] + report["warmup"] * self.warm_size + self.count
                self.lag = 0
            record = read_exact(self.source, self.stride)
            arrived = clock()
            if not self.partial:
                self.first = arrived
            self.hasher.update(record)
            self.lag = max(self.lag, arrived - self.next_us)
            self.partial += 1
            self.count += 1
            report["arrived"] = self.count
            report["arrived_in_window"] += int(arrived <= report["window_us"])
            self.next_us = self.count * 1_000_000 // self.rate
            if self.partial == self.plan[len(self.ready)][1]:
                self.ready.append(dict(offset=self.offset, first_us=self.first, formed_us=arrived,
                                       formation_us=arrived - self.first, arrival_lag_max_us=self.lag,
                                       raw_sha256=self.hasher.hexdigest()))
                self.partial = 0
                report["offered"] += 1
        return self.next_us if len(self.ready) < len(self.plan) else None

    def records(self, index):
        # The producer's sequential file cursor must not move during dispatch.
        length = self.plan[index][1] * self.stride
        data = os.pread(self.source.fileno(), length, self.ready[index]["offset"] * self.stride)
        if len(data) != length:
            raise ValueError("incomplete group at dispatch")
        return data


def queue_profile(rows, window):
    """Sample scheduled but unstarted groups at 100 ms and at cutoff, before drain."""
    arrivals = [row["arrival_us"] for row in rows]
    starts = [row["arrival_us"] + row["queue_us"] for row in rows]
    ordered = sorted(starts)
    bins = []
    oldest = 0
    for start in range(0, window, 10_000_000):
        stop = min(start + 10_000_000, window)
        depths, ages = [], []
        for tick in range(start, stop, 100_000):
            t = min(tick + 100_000, stop)
            due = bisect_right(arrivals, t)
            while oldest < due and starts[oldest] <= t:
                oldest += 1
            depths.append(due - bisect_right(ordered, t))
            ages.append(t - arrivals[oldest] if oldest < due else 0)
        bins.append(dict(end_us=stop, samples=len(depths), mean_depth=mean(depths),
                         max_depth=max(depths), mean_age_us=mean(ages), max_age_us=max(ages),
                         end_depth=depths[-1], end_age_us=ages[-1]))

    def slope(key):
        if len(bins) < 2:
            return None
        times = [b["end_us"] / 1e6 for b in bins]
        center = mean(times)
        return sum((t - center) * b[key] for t, b in zip(times, bins, strict=True)) / sum(
            (t - center) ** 2 for t in times)

    return bins, dict(depth_per_s=slope("mean_depth"), age_us_per_s=slope("mean_age_us"))
