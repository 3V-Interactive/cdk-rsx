# Fresh persistent mo:fast comparison on PocketIC 16

16 October 2026. This experiment compares **endpoint body and inner-loop
instructions**, not total canister-call cost. Both runtimes execute work before
and after those intervals. In particular, a separate Motoko diagnostic observes
about 804,000 instructions before the first source-level counter on a single-key
request. Its runtime and Candid decoder can touch heap regions before the measured
body. This makes the placement of small objects consequential and prevents
reading these ratios as whole-call ratios.

The normalized comparison changes the diagnosis. At 100,000 entries RSX retained
Map builds cost **5.49×** mo:fast, but its independent-message 32-key lookup batch
costs **0.55×** mo:fast. Repeating the same key 64 times costs **1.52×**. Queue
remains expensive in RSX: build **20.02×**, push32 **52.62×**, pop32 **42.01×** in
the endpoint interval. The historical approximately 28× Map build comparison
used different execution environments and state warming. It should not be the
general description of the remaining gap.

All **432 samples** passed. They comprise 144 workloads with three trials each,
using **54 freshly installed canisters**: one per structure, implementation,
size and trial. Point workloads restore that canister's populated snapshot.
Every body and loop instruction
counter is identical across trials. The [tables](TABLES.md) contain all sizes, both placements,
representative inner loops, and committed memory capacities. The
[raw report](results.json) retains setup chunks and exact artifacts/provenance.

## What matches

- Exact same PocketIC 16 server binary as current RSX benchmarks, an application
  subnet and server defaults. SHA-256:
  `69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792`.
- All six artifacts use memory64. Motoko uses enhanced orthogonal persistence.
- Both implementations retain their collections in actor-rooted memory between
  messages. Motoko uses one persistent `memory` record containing the collection;
  no transient actor collection or method-local setup.
- Map uses the current RSX protocol: shuffled full-width unsigned 64-bit keys,
  the same Fisher–Yates LCG seed, small ordinal `Nat64`/`u64` values, and direct
  mo:fast Nat64 comparators. Build messages contain up to 1,024 keys; an inner
  counter surrounds each group of up to 64.
- Queue uses consecutive `Nat64`/`u64` values, 512 pushes per build message, and
  matching push-back/pop-front operations against RSX Deque. Popped optional
  values are collected inside the timed interval in both languages.
- Setup and point operations are separate committed messages. Every point
  workload restores the identical populated canister snapshot first. Single,
  32-operation and 64-operation workloads are distinct messages; no warmup.
- Counter 0 intervals start after Candid decoding and request preparation. RSX
  body includes its root scope, while inner excludes opening/finalization.
  Motoko has no corresponding Store scope. Map flag arrays are allocated before
  body timing and checked afterward in both implementations.

## Checks and limitations

The runner verifies every Map entry after setup, every touched value after a
mutation, and the expected size after every point. It verifies the complete
Queue by draining it and checking every optional value, then restores its saved
snapshot before timing points. Appended values are checked by an untimed query.
The query implementation differs (Motoko iterator versus RSX indexed get), but
that query is after timing and does not modify the next restored snapshot.
These checks establish the measured outcomes; Map mutation checking does not
independently rescan untouched entries after every mutation.

`get-repeated64` contains the first lookup followed by 63 same-key lookups. It is
not a separately timed already-warm pass. Fresh-message access does not mean
physical disk cold; the runtime may have touched pages before the first counter.
Request decoding, reply encoding, post-endpoint GC, and final IC accounting are
outside these deltas. Absolute counter values at the loop end also exclude
subsequent work and are not whole-call totals.

This retains each implementation's actual layouts: mo:fast's B-tree with managed
values versus RSX's B+ tree and checked byte blocks; its linked/chunked Queue
versus RSX's indexed Deque. Algorithms were not normalized. A hypothetical
RSX architecture that makes the queue cheap while preserving these rooted
semantics is promising; these results do not isolate which individual layer
causes the difference. In particular, Map's independent-message workload
performance is already competitive and should not be sacrificed for a smaller
warm-only loop count.

The Motoko compiler, plugin binaries, plugin sources, public modules and core
inputs are recorded in [build.json](build.json). The current compiler hash
matches both plugin manifests. RSX Wasm files are exact copies of the final
shared-optimization artifacts (including matching hashes), with their source
manifest copied under `artifacts/`. Their full source archive remains at
`research/artifacts/2026-10-16-store-implementation/final-source.tar.gz` in this
repository. Both source and artifact hashes were checked after the run by
[report.py](report.py); see [verification.json](verification.json). An independent
agent reviewed the contracts, runner, memory64 sections, hashes and result ratios.

## Separate absolute-counter diagnostic

The `boundary/` directory holds additional Motoko artifacts, source and results.
They add a method returning absolute counter 0 at source method entry, after
request preparation, and after the selected operation loop. They preserve
persistent setup and snapshot restoration and verify all lookup results. They
are diagnostic artifacts, not replacements for the frozen matched cohort.
Changing code can change heap placement, so do not add their entry counters to
the primary cohort's deltas as if measured in the same execution. Current RSX
artifacts expose only deltas; a matched full runtime-boundary comparison is
still future work.

Selected absolute counters (three identical trials). `End` is immediately after
the operation loop, before constructing the outer measurement record, Candid
reply encoding and subsequent runtime work. Queue's output array is constructed
inside the timed loop interval.
These are totals for the row's batch, not per-operation values.

| Diagnostic | Entries | Operations | Source entry | Prepared | End |
|---|---:|---:|---:|---:|---:|
| Map single get | 100 | 1 | 644,219 | 644,723 | 646,479 |
| Map single get | 10,000 | 1 | 804,219 | 804,723 | 1,447,233 |
| Map single get | 100,000 | 1 | 804,219 | 804,723 | 2,007,874 |
| Queue push | 100 | 32 | 643,711 | 643,938 | 664,910 |
| Queue push | 100,000 | 32 | 803,711 | 803,938 | 904,910 |
| Queue pop | 100,000 | 32 | 803,716 | 803,943 | 821,627 |

The Queue diagnostic accepts `(pop, count)` instead of the primary endpoint's
request record and executes a simple loop; it explains counter boundaries, not
an exact correction for the primary API. Its push32 loop at 100,000 also costs
about 80,000 more instructions than the primary artifact's loop, consistent
with an additional region charge but not isolating its cause. This illustrates
why mixing counters from different artifacts is invalid. No absolute counter is
available for RSX in this cohort. Runtime-prefix optimization and a future
matched entry/end instrumented cohort should be considered separately from
collection loop optimization.

For current tuning, the Queue inner-loop gap also remains large: at 100,000,
RSX retained push32 costs 29,707.6 versus 609.2 instructions per operation;
pop32 costs 21,149.5 versus 562.4. These intervals exclude RSX root scope entry
and finalization. Merely removing that scope overhead cannot close the loop gap.

## Reproduction

All writes remain inside this repository. `build.py` reads the local compiler
bundle and neighboring plugin/core repositories and freezes copies here. Running
it again intentionally rebuilds artifacts and provenance, so preserve this
directory first when collecting a new revision.

```sh
cd /srv/shared/code/icrustmem
python3 research/experiments/next/matched-mofast/build.py
source ver1/tools/env.sh
export CARGO_TARGET_DIR="$PWD/bench/target"
export TMPDIR="$PWD/research/experiments/next/matched-mofast/tmp"
cargo build --locked --release \
  --manifest-path research/experiments/next/matched-mofast/runner/Cargo.toml \
  --bin matched-mofast-runner
bench/target/x86_64-unknown-linux-gnu/release/matched-mofast-runner
python3 research/experiments/next/matched-mofast/report.py
```

`MATCHED_SIZES`, `MATCHED_TRIALS`, and `MATCHED_OUT` select a smaller pilot.
Use sizes of at least 64. `pilot.json` is the one-trial 100-entry qualification;
`results.json` is the complete three-trial 100/10,000/100,000 run.
