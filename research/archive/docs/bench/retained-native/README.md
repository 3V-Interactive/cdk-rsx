# Direct retained collections on the IC

Current public endpoints use bounded native Wire with argument tuples and
direct return values; the builder emits and validates `.wire.json`. Historical
source-pinned artifacts keep their original protocol and must be rebuilt before
running the current driver.

This independent workspace compares native retained Map, HashMap and Vec through
scoped module bindings against encoded stable collections, explicitly labelled
encoded retained controls, and ordinary runtime heap collections. The declarative
actor root attaches one service; its versioned memory combines
`entities: retained::Map<u64, Entity>` and `history: stable::Map<u64, u64>`.
Native Entity values use `#[repr(C)]` and `#[derive(Clone, Copy, Retained)]`, without
a storage codec. This prototype supports fixed, reference-free native values.

```sh
bash bench/retained-native/run.sh
```

Defaults: 100, 10,000, 100,000 entries; three trials; six independent PocketIC16
instances in parallel. `BENCH_SIZES=100 BENCH_TRIALS=1` selects a smoke run.
`BENCH_KINDS=native-map,stable-map,heap-btree-map` selects explicit controls.
`BENCH_JOBS=12` increases concurrent instances.

Every size/implementation has its own populated canister. Population commits in
1,024-entry messages; every entry is checked against its exact expected value
before snapshotting. Restore the same snapshot before every measured point,
batch or scan, then execute one untimed `benchmark_warmup` no-op update. The
population sequence and each 32-call sequence also receive one no-op before
measurement begins; there are no warmups between the 32 measured calls. Record
its reply and cycle/time receipt separately and take measured cycle balances
afterwards. Read measurements run as updates; actual queries independently
verify contents. Warm batches perform an untimed first lookup pass before the
hot interval, with that work still included in the complete body interval.
Timed operations consume returned values in checksums and counts. “Cold” means
an independently restored measurement after the explicit no-op execution setup,
not a flushed host cache or a guarantee that every relevant region is untouched
before the body counter. The IC resets memory tracking for each measured call;
the preceding update does not prepay that call's first-access charges.
Wire decoding and runtime setup can touch a region shared with heap data first.

Public single operations include normal scoped collection access. Admitted batch
intervals isolate direct algorithms after preparation and allocation; they are
reported alongside complete body costs. Main/stable memory numbers are allocated
IC memory capacities, not live-object bytes. Main memory includes the SDK's
reserved runtime area. Store counters describe its own managed allocations;
ordinary heap controls do not appear in those counters. Remaining main/stable
capacity is measured against 6 GiB/500 GiB respectively, not reported as an
allocator free-space count.

Ordinary std collections use different algorithms and layouts and have no root
ownership or upgrade persistence. Same-core native heap controls use identical
lookup and slot code. Their growth wrappers differ: the heap Hash helper
reinserts rows and recomputes hashes, while retained Hash reuses saved hashes;
heap Vec copies existing rows when resizing, while retained Vec appends segments.
The std Hash control uses SplitMix64 rather than RSX's XXH64. These controls
isolate useful parts of the overhead, but do not establish allocator parity.

Four freshly transformed artifacts exercise actual IC lifecycle behavior:

- V1 has native/stable data attached through the service's opaque memory.
- V2 upgrades the root and preserves the unchanged child handle.
- An incompatible V1 physical Entity layout must fail KEEP with SchemaMismatch,
  leaving the old Wasm and saved data usable.
- Root V3 upgrades the child's V1 memory to V2, explicitly converts 256 native
  Entity values to a new physical representation, and keeps stable history.

The same qualification checks normal and growth-triggering trap rollback,
privileged query-write discard, fresh writes after KEEP, and ordinary heap reset
on upgrade. A module-owned fixture creates and seeds all three native collections
before attachment, retains a stable alias after primary detach, drops the final
edge and drains disposal through bounded maintenance messages. Scope finalization
can queue child retirements after the current maintenance callback ends; the
runner checks committed postmessage counters until the backlog is empty. A stale
transient handle must fail after retirement. The fixture does not claim forced
allocator-reuse coverage. Trusted raw Store access appears only in the explicitly
labelled query-discard qualification hook.

Each result directory records exact source manifests, canonical Wasm checks,
artifact hashes, typed PocketIC results and a Markdown report. It is rejected
if sources change during build or measurement. An unchanged artifact set can be
reused for runner-only changes with `RETAINED_NATIVE_REUSE=/absolute/result/path`;
the script requires the originating build's source guard, compares every SDK,
canister, protocol and manifest input, copies exact Wasm hashes, rechecks the generated Wire interface,
and records the lineage. A source change to the SDK or canister requires rebuilding.
Failed and diagnostic archives remain explicitly labelled; only a final guarded
run is evidence for the current SDK.

## Consecutive whole actor calls

The default suite also includes four sequences of 32 separate update calls:
same middle key, 32 near keys, 32 far keys, and a stride-based spread trace. Each
trial restores once before its sequence. No canister query, status, snapshot,
start or stop runs between the 32 updates. The repeated request is encoded once
on the client, and every actual reply is decoded and checked. Raw per-call data
is stored in `consecutive_samples`; reports compare call 1 with calls 2–32.

To run only those sequences, reusing an unchanged qualified artifact set:

```sh
RETAINED_NATIVE_REUSE="/absolute/matched-wire-archive" \
BENCH_MODE=consecutive BENCH_SIZES=100,10000,100000 BENCH_TRIALS=3 BENCH_JOBS=12 \
bash bench/retained-native/run.sh
```

`Sample.body` and `Sample.hot` remain endpoint instruction intervals; they do not
include the entire actor call. Direct PocketIC host inspection records cycle
balances around each update without executing a canister or an IC round. The
observed debit includes full update charging and any other charged debits; it is
reported as cycles, never converted to whole-call instructions. Auto-progress is
disabled; automatic update-round time advancement is recorded, and each update
must produce a positive debit. The runner does not advance time explicitly. The earlier frozen benchmark archive is preserved.

Measured results: [32 consecutive calls](../../../../experiments/2026-10-18-retained-map-access/consecutive-2026-10-18.md) and the
[original isolated-call and admitted-loop comparison](../../../../experiments/2026-10-18-retained-map-access/benchmark-2026-10-18.md).
The consecutive report includes observed whole-update cycle debits while keeping
endpoint body/hot instruction counts separate.

The default isolated cases also include two exact, repeated-middle-key loops of
32 lookups without an untimed warmup. `same-key-point-get-32` invokes the ordinary
public lookup each iteration inside one actor call. `same-key-get-32` uses one
admitted native reader for the entire batch. Their body totals include root
access and finalization; divide by 32 only when presenting average cost per
lookup. They are recorded separately so the plain loop comparison does not
silently benefit from the native batch API.

## Key-space distance

`same` repeats the middle key. `near` visits 32 contiguous ordered ranks starting
at the middle. `far` chooses ranks `floor(i*(size-1)/31)` for `i=0..31` and visits
alternating lowest/highest selected ranks, including the minimum and maximum.
Map keys are twice their ranks, matching the populated even-key set. These are
key-space distances, not claims about physical addresses: shuffled insertion
can place adjacent or distant keys differently in memory.

The exact same traces run as 32 separate updates and as 32 ordinary public
lookups inside one update, without a warmup. All individual sample request keys
and per-call body/hot counts are retained. Both single-call loops and separate
calls now also record observed whole-update cycle-balance debits. Separate
controls measure the first and second lookup of one middle key in one execution,
and first/second passes over 32 same or far keys. Those explicit warm controls
are labelled separately from the ordinary public-loop comparison.

Measured [same, near and far key-space traces](../../../../experiments/2026-10-18-retained-map-access/key-distance-2026-10-18.md) include
matched separate-call/one-call costs and the first-versus-second heap lookup probe.
