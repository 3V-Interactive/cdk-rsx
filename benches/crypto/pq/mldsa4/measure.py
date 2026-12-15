"""Wasmtime fuel, linear stack and matched, unmetered latency diagnostics."""
from hashlib import sha256
import json
from pathlib import Path
import statistics
import subprocess
import sys
import time

import wasmtime as w

ROW = 3768
KEY = 1312
MAX = 500
WORK = 2 << 20
SIZE = 28736
OUT = WORK + 65536
INPUT = 3 << 20
FUEL = 10**10
MARK = b"\xa5"
SIZES = (1, 31, 32, 99, 100, 499, 500)
POPS = ("one", "mixed", "ragged", "distinct0")
MODES = ("control", "candidate")


def digest(data):
    return sha256(data).hexdigest()


class Batch:
    def __init__(self, path, n, oracle):
        self.n = n
        self.name = path.name
        data = path.read_bytes()
        assert len(data) == MAX * ROW and digest(data) == oracle[self.name]["sha256"]
        self.expected = bytes(oracle[self.name]["expected"][:n])
        self.sha = digest(data[:n * ROW])
        rows = [data[i * ROW:(i + 1) * ROW] for i in range(n)]
        keys = [row[:KEY] for row in rows]
        self.keys = len(set(keys))
        self.order = sorted(range(n), key=keys.__getitem__)
        self.sorted = b"".join(rows[i] for i in self.order)


def engine(meter):
    cfg = w.Config()
    cfg.wasm_memory64 = True
    cfg.consume_fuel = meter
    return w.Engine(cfg)


def disassemble(path):
    return subprocess.check_output(["wasm2wat", "--enable-memory64", path], text=True)


def stack_copy(path, bits):
    wat = disassemble(path)
    ptr = "$__stack_pointer"
    assert wat.count('(export "memory"') == 1 and f"global.set {ptr}" in wat
    low = f'(global $low (export "low") (mut i{bits}) (i{bits}.const 0))'
    wat = wat.replace('(export "memory"', low + ' (export "memory"')
    update = (f"global.set {ptr} global.get {ptr} global.get $low i{bits}.lt_u "
              f"if global.get {ptr} global.set $low end")
    return w.wat2wasm(wat.replace(f"global.set {ptr}", update))


class Probe:
    def __init__(self, runtime, module, callback=None):
        store = self.store = w.Store(runtime)
        imports = []
        if callback is not None:
            signature = w.FuncType([w.ValType.i32()], [])
            imports.append(w.Func(store, signature, lambda event: callback(store.get_fuel(), event)))
        assert len(module.imports) == len(imports)
        ex = w.Instance(store, module, imports).exports(store)
        self.run = ex["run"]
        self.mem = ex["memory"]
        self.sp = ex["__stack_pointer"]
        self.top = self.sp.value(store)
        self.low = ex.get("low")
        self.capacity = self.mem.data_len(store)
        assert ex["__heap_base"].value(store) < WORK - 8
        self.mem.write(store, MARK * (SIZE + 16), WORK - 8)

    def call(self, batch, timed=False):
        store, mem = self.store, self.mem
        mem.write(store, batch.sorted, INPUT)
        mem.write(store, MARK * (MAX + 16), OUT - 8)
        if self.low:
            self.low.set_value(store, self.top)
        if not timed:
            store.set_fuel(FUEL)
        start = time.perf_counter_ns()
        keys = self.run(store, INPUT, batch.n, WORK, OUT)
        elapsed = time.perf_counter_ns() - start
        assert keys == batch.keys and mem.data_len(store) == self.capacity
        assert self.sp.value(store) == self.top
        assert mem.read(store, INPUT, INPUT + len(batch.sorted)) == batch.sorted
        assert mem.read(store, WORK - 8, WORK) == mem.read(store, WORK + SIZE, WORK + SIZE + 8) == MARK * 8
        assert mem.read(store, OUT - 8, OUT) == MARK * 8
        assert mem.read(store, OUT + batch.n, OUT + MAX + 8) == MARK * (MAX - batch.n + 8)
        original = bytearray(batch.n)
        for i, result in zip(batch.order, mem.read(store, OUT, OUT + batch.n), strict=True):
            original[i] = result
        assert original == batch.expected, (batch.name, batch.n)
        if self.low:
            return self.top - self.low.value(store)
        return elapsed if timed else FUEL - store.get_fuel()


def load(root, n):
    oracle = json.loads((root / "oracle.json").read_text())
    return {name: Batch(root / name, n, oracle) for name in oracle}


def measure(build, inputs):
    runtime = engine(True)
    for bits in (32, 64):
        for backend in ("scalar", "simd"):
            modules = {}
            for mode in MODES:
                path = build / mode / f"{backend}{bits}.wasm"
                plain = path.read_bytes()
                tracked = stack_copy(path, bits)
                print(json.dumps(dict(mode=mode, bits=bits, backend=backend, size=len(plain),
                                      sha=digest(plain), stack_sha=digest(tracked))))
                modules[mode] = [w.Module(runtime, b) for b in (plain, tracked)]
            for n in SIZES:
                batches = load(inputs, n)
                for pop in (*POPS, "rotating"):
                    # First call on a new instance, then reuse the dirty workspace.
                    # Every mutation is followed immediately by the original batch.
                    if pop == "rotating":
                        sequence = [f"distinct{i}" for i in range(5)]
                        for i, pattern in enumerate(("wrong", "early", "partial", "wrong", "partial")):
                            sequence.extend([f"distinct{i}.{pattern}", f"distinct{i}"])
                    else:
                        sequence = [pop, pop, pop + ".wrong", pop, pop + ".early", pop, pop + ".partial", pop]
                    probes = {mode: [Probe(runtime, m) for m in modules[mode]] for mode in MODES}
                    seen = {}
                    for step, name in enumerate(sequence):
                        batch = batches[name]
                        results = {mode: [p.call(batch) for p in probes[mode]] for mode in MODES}
                        # The same valid input must still exercise the same work
                        # after rejection and after overwriting the workspace.
                        assert seen.setdefault(name, results) == results
                        print(json.dumps(dict(bits=bits, backend=backend, n=n, population=pop,
                                              keys=batch.keys, step=step, file=name, input=batch.sha,
                                              verdict=digest(batch.expected), accepted=sum(batch.expected),
                                              fuel_stack=results)))


def latency(build, inputs):
    runtime = engine(False)
    batches = load(inputs, 100)
    for bits in (32, 64):
        for pop in (*POPS, "rotating"):
            probes = {mode: Probe(runtime, w.Module.from_file(runtime, build / mode / f"simd{bits}.wasm"))
                      for mode in MODES}
            samples = {mode: [] for mode in MODES}
            for i in range(51):
                batch = batches[f"distinct{i % 5}" if pop == "rotating" else pop]
                for mode in MODES if i % 2 == 0 else reversed(MODES):
                    samples[mode].append(probes[mode].call(batch, timed=True))
            for mode, series in samples.items():
                warm = sorted(series[11:])
                print(json.dumps(dict(bits=bits, population=pop, mode=mode, first_ns=series[0],
                                      median_ns=statistics.median(warm), p95_ns=warm[37], samples_ns=series)))


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Run with assertions enabled")
    {"measure": measure, "latency": latency}[sys.argv[1]](Path(sys.argv[2]), Path(sys.argv[3]))
