# Shared runtime small segments

Candidate based on `296f6309`; source is isolated in branch
`experiment/runtime-segments`. This changes only the cdk-rsx transient runtime
allocator. Actual Wasm lifecycle and matched RRT Heavy16 qualification are pending.
HRRT has a separate allocator and does not acquire this change automatically.

Ordinary requests with alignment at most eight and payload at most 8,184 bytes
share fixed slots. There are 71 compiled classes: eight-byte strides through 256
bytes, then eight subdivisions per power of two through 8,192 bytes. Each slot
has an eight-byte prefix; a tagged u32 at payload minus four identifies a compact
segment row relative to the complete runtime base. Free-slot u16 links reuse
payload bytes. No lookup is added to ordinary payload access. Larger and
over-aligned requests retain the general free-bin allocation specialization.

Requested segment payloads are 4,096 bytes for strides through 1,024, and 16,384
bytes above that. Their alignment is eight, not absolute 4/16/64 KiB alignment.
The backing Arena includes header/alignment/class rounding: these requests
normally consume 4,608 and 18,432 physical bytes respectively. Slot tails and
class rounding are additional capacity costs. The existing 32-KiB codec partition,
origin routing, protected bootstrap gap, startup profile and retained Store are
unchanged. Allocations may survive calls and await; neither scope nor message
completion frees them. Default GlobalAlloc zeroed allocation still clears the
requested payload. Reallocation preserves old bytes and ownership on failure.

One authoritative row is 24 bytes: data/previous/next relative offsets (u32),
free/bump/live/slot-count/stride/class (u16). A 4,080-byte bank holds 170 rows.
Banks reserve from the free high ends of lower then upper general extents,
shrinking the raw Arena limit; reservation never crosses a live allocation or
the protected gap. Only claimed rows are initialized. Retired rows are reused;
banks remain reserved until startup, including a bank reserved just before a
failed segment request. The complete transient capacity is less than 2 GiB, so
the tag bit is disjoint from both row offsets and raw Arena backreferences.
All scalar controls and class heads still fit the existing aligned 4-KiB runtime
control object, with a native-visible compile-time assertion.

Full segments leave their class's nonfull list. Freeing into one reinserts it;
all neighbor changes affect compact rows. At most one warm empty segment per
class is retained, always at the head. On allocation pressure the allocator
checks at most 71 heads, returns empty backings, and retries. This has no scan
proportional to the population of full or partial segments.

The first draft placed banks between ordinary allocations. A native burst of
400 x 8,184-byte objects needed 200 rows/two banks; after draining in an 8-MiB
fixture it could not satisfy a 6-MiB request. This was a real capacity defect.
Tail reservation plus bounded warm-empty trimming fixes the unchanged gate.
The superseded executable draft is not retained. Remaining bank reservation and
slot slack must still be included in actual memory/performance comparisons.

Native checks use the pinned compiler and an exclusive target lease:

```sh
export CARGO_TARGET_DIR=/srv/shared/code/icrustmem/rrt/tmp/perf-round2/targets/contract-pair
source /srv/shared/code/icrustmem/ver1/tools/env.sh
cargo metadata --manifest-path ver1/Cargo.toml --offline --locked --format-version 1 > /dev/null
cargo test --manifest-path ver1/Cargo.toml -p cdk-rsx-platform --offline --locked --lib
cargo test --manifest-path ver1/Cargo.toml -p cdk-rsx-platform --offline --locked --lib --features page-profile
```

The original 20 native tests passed before the edit. The candidate passes 25
tests normally and 26 with page-profile (about 4.2 seconds each). New checks cover
all small payload sizes, alignments through 4,096, realloc growth/shrink/failure,
raw-small fallback, upper-origin slots and banks, protected gaps, 200 simultaneous
rows and their reuse, burst/drain/large allocation, repeated terminal reservation
with live predecessors, and 6,000 deterministic mixed operations with independent
live-byte/interval/free-chain checks. These host checks are test-only. They do not
establish real IC page charges, throughput, rollback or KEEP safety.

The benchmark owner exclusively controls Heavy16 builds/targets; lifecycle
qualification has separate fixtures and actual artifacts. Adoption requires
unchanged work and recovery behavior, actual startup/KEEP/trap/await checks,
whole-call instructions/cycles, latency, actual Wasm memory and memory-region
traces. Simulator advantages are hypotheses, not production measurements.
