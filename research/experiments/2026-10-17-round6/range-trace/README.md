# Ordered native backing requests

This isolated diagnostic targets committed baseline
`0ad1dd5d2ebc913f440fab974686982b75f28477` and the ordinary full benchmark
`bench/results/2026-10-17-045958`. It records eight cases: Map and HashMap,
100,000 entries, retained and stable placement, `get_hit_single` and
`get_hit_batch32`. The benchmark sources and workloads remain uninstrumented.

Each collection has its own Store, actor root and module, matching its ordinary
benchmark's complete persisted fields: root `{ bench }`, Map module
`{ entries, scratch: Option<Map> }`, HashMap module
`{ data, scratch: Option<HashMap> }`. There are no other collections in the graph.
The root stays retained; child construction selects the requested placement.
The native Actor binding directly exposes the benchmark service, without an
extra service container. Names and field types preserve structural schemas.

Population uses the exact protocol LCG shuffle and 512-key actor update scopes.
Map inserts shuffled `key_of(index)` with value `index`; its fill projects the
module field per key and keeps 64-key measurement chunks in one scope. HashMap
inserts `shuffled(size).map(ordinal)`, with equal integer keys and values; it
projects its collection once per batch. HashMap insertion is shuffled, although
its key domain is the sequential integers. Untimed full verification follows
the ordinary runner's verification key order. Single reads use ordinal 50,000;
the 32-key spread is `i * 99_999 / 31`, mapped through `key_of` only for Map.
`source.json` pins fixture sources and the exact ordered population digest
(little-endian u64 keys), along with complete read key lists.

Recording starts immediately before `Actor::read` and ends after it returns.
This includes actor catalog validation, module field projection and collection
requests. Each case gets a fresh immutable read scope. The populated Store and
bound actor are reused for the two read-only cases, so startup/location caches
remain warm as in an open actor; scope-local access caches are fresh. No IC
message cache state, snapshot restoration, query heap discard or charged access
state is simulated. Setup, verification, assertions and JSON output are outside
recording. The read cases cannot write through this wrapper.

Both physical backings use VecMemory. Retained `with_bytes` lends its bounded
slice; stable `with_bytes` resizes the supplied scratch and copies the whole
requested range. Explicit `read` copies in either bank. The copy path logs only
one request and calls the inner VecMemory directly, avoiding a second wrapper
event. A shared event list preserves call order across both banks. It neither
records native scratch pointers nor installs a global allocator hook.

JSON Lines output gives each case's exact keys/returned values, then each request
with bank-local offset, length, copy/lend mode and zero-based order. `overlap_4k`
and `membership_64k` contain `[bucket index, overlapping requested bytes]` pairs.
Bank summaries count how many requests overlap each 4 KiB bucket and list 64 KiB
membership; access summaries separate request counts and bytes by copy/lend.
These are **native address arithmetic**, not IC charged tracking regions,
physical faults, Wasm heap addresses, syscall costs or instruction estimates.
A lent extent bounds bytes the callback could inspect; it does not show the
subset actually loaded. A copied extent covers the complete copy request.
Repeated bucket membership is not a measurement of repeated IC charging.

The diagnostic mirrors only the relevant native schema, population and get
paths. It omits generated root lifecycle hooks, Candid preparation/encoding,
endpoint dispatch, timers, instruction counters, Output's non-storage metadata,
and the actual Wasm retained/stable implementations. Those differences prevent
claiming this is the benchmark executable or equating native work with IC cost.
It borrows the tracing wrapper pattern from `map_scan_windows.rs` and native
Actor setup from `access_trace.rs`; none of that older fixture's measurements or
four-collection graph is reused. It adds no production mechanism.

The measurement owner runs this after independent source review, using the
pinned compiler and existing shared target. No separate source tree or target
copy is needed. From the repository root:

```bash
source ver1/tools/env.sh
mkdir -p research/artifacts/2026-10-17-round6/range-trace
cargo run --offline --release \
  --manifest-path research/experiments/2026-10-17-round6/range-trace/Cargo.toml \
  > research/artifacts/2026-10-17-round6/range-trace/trace.jsonl
```

The run owner should retain compiler/build receipts and pin the live production
closure separately. `source.json` records authoring inputs and is not a claim
that a run occurred. Changes to these inputs require a refreshed pin and review.
