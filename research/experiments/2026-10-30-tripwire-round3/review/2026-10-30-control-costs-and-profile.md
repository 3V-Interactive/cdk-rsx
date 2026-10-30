# Round 3 independent IC review

The selected control independently reconciles again. This reviewer ran no Cargo,
builder, server, canister call or benchmark. Writes are confined to this review
directory. The copied audit scripts leave the previous evidence unchanged.

[The repeated raw audit](control-raw-audit.json) rehashes all 1,648 explicitly
indexed trace shards, 996 archived source files and 24 artifact outputs. All
44,252 rows reconcile: 25,073 finished replicated entries and 19,179 discarded
query entries. No reported capture truncation, dropped executions/instructions,
unknown callback roles or cycle residual is present. The
[repeat comparison](control-audit-repeat-comparison.json) agrees exactly with
the previous combined audit's work and cost measurements. This reread selects
the outer harness `manifest.json`, so it additionally verifies six wrapper/host
outputs beyond that audit's inner canonical manifest of 18 outputs; this is the
only raw-audit field difference.

Installed Wasm is `89c6f4fe6a9b8a84e486aae7603e65edbf000fe72cac02009f3c57eb7c661b60`,
3,648,656 bytes. Raw Wasm is
`c48ef14f84b66a1000001b0bc993801452fc18da778d274f493efb2dc2465945`,
3,537,635 bytes. [WABT sections](control-wabt-sections.txt) and
[derived cost buckets](control-cost-buckets.json) retain exact artifact hashes
and callback-table origins. Factory `c58f99e2` / SDK `ca57c291` are the review
context; they do not rename the measured archived source revisions.

| Finished replicated entry role | Entries | Complete I | Included page I | Other I by subtraction |
| --- | ---: | ---: | ---: | ---: |
| Ingress `start` | 18,000 | 13,141,984,503 | 12,896,160,000 | 245,824,503 |
| Timer executor | 856 | 45,054,790,500 | 9,509,040,000 | 35,545,750,500 |
| `reactor_receive` | 2,428 | 10,331,556,823 | 6,553,040,000 | 3,778,516,823 |
| Transport reply | 2,428 | 13,006,374,414 | 12,474,720,000 | 531,654,414 |
| Global timer | 505 | 323,189,947 | 310,880,000 | 12,309,947 |
| Timer reply | 856 | 458,943,277 | 456,320,000 | 2,623,277 |
| Total | 25,073 | 82,316,839,464 | 42,200,160,000 | 40,116,679,464 |

Page charges are 51.2655% of complete instructions. The timer executor contains
88.6059% of the non-page remainder; receive contains 9.4188%. That remainder
still includes static Wasm, bulk operations, APIs and runtime work. It is not
isolated copying, serialization or CPU cost. Ingress plus transport replies
contain 25,370,880,000 page instructions; eliminating fixed copies in a shared
entry path can matter through placement even where the explicit copy is small.
The existing raw trace cannot identify each faulting object or source line.

The exclusive cycle decomposition is:

| Captured/derived component | Cycles |
| --- | ---: |
| Wasm64 instruction conversion, 2 × complete I | 164,633,678,928 |
| 25,073 execution bases × 5,000,000 | 125,365,000,000 |
| Ingress | 30,123,776,000 |
| 3,284 request call bases × 260,000 | 853,840,000 |
| 23,409,847 charged request bytes × 1,000 | 23,409,847,000 |
| 33,696 settled reply bytes × 1,000 | 33,696,000 |
| Total | 344,419,837,928 |

These values use captured Normal/Application/13-node parameters. Page costs
are already inside complete I and the instruction-cycle row. Fixed execution
bases account for 36.40% of total cycles and remain when physical entries match.
With unchanged calls/bytes/fees, an instruction delta changes cycles by exactly
twice that delta. A 1% complete-instruction reduction therefore saves about
0.4780% of total cycles in this control. Scheduler round overhead is a separate
capacity view and is not added to this cycle bill.

The frozen explain document is
`playground/tripwire-heavy16-20261029/profiling/pocket-ic-explain-frozen6a.json`,
SHA-256 `bc0db6fdf63d0a2e237f57f7505f845d83e23f203eaaffbcb498be3142b34229`.
It identifies the actual frozen PocketIC binary
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
Every audited row satisfies `page I = 80,000 × (access64 + dirty64)`.
Host copies and Wasm operations share this first-access/first-dirty tracking.
Later messages/callbacks start fresh epochs; DTS continuation slices preserve
their physical execution's epoch. Earlier-message warmup cannot remove the tax.

The same frozen document prices `call_data_append` at `500 + 50 × bytes`
instructions. Streaming identical bytes preserves that variable tariff. The
captured peer arguments exclude method names and contain 23,330,723 bytes;
self-call arguments contain 6,848 bytes. Their combined 50I/byte component is
1,166,878,550 I. This is a tariff-derived view, not a measured API profile or a
removable budget. Each extra nonempty append adds 500 I plus its guest work.
Coalescing is necessary when replacing one contiguous append with spans.

The most promising bounded investigations are generated fixed-header copies and
repeated passes in the timer executor, followed by a private validated-row path
in receive. The latter can reuse the existing complete row validation without
repeating generated fixed-header materialization. Preserve the bool, principal,
extent, monotonic payload-end and complete-consumption checks before admitting
any row; keep the proof private and its borrowed row owner synchronous. The
existing typed variant-offset fixtures are useful contract guards. Scatter/gather
can avoid the temporary payload buffer and its page writes, but must retain exact
row/data order, full integer domains and saved retry bytes. The prior rejected
4 KiB chunk and split-owner experiment does not establish object-level fault
attribution and should not be repeated as a presumed win.

## Bounded diagnostic capture

The existing `rrt/tools/profile-heavy-slice.mjs` can profile the exact installed
control bytes. No new build is needed for flat original-function, API and page
rankings. On a server owned and selected by the root agent:

```sh
TAKT_BUILD_DIR=/dev/shm/tripwire-opt-20261030/combined-artifacts \
RRT_PIC_SERVER_URL="$REVIEW_SERVER_URL" \
POCKET_IC_BIN=/srv/shared/code/newstack/playground/private-frozen-binaries/sha256/6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6/pocket-ic \
bun rrt/tools/profile-heavy-slice.mjs \
  --mode=on --warmup-rounds=4 --capture-rounds=1 \
  --capture-arrivals=false --profile-count=8 \
  --output=/dev/shm/tripwire-r3-20261030/control-profile-drain8
```

This creates a fresh 16-canister instance, executes four unchanged canonical
Heavy arrival rounds, then captures a clearly labeled drainage round without
new ingress. Disabling capture arrivals avoids exhausting the first eight
profiled physical attempts on ingress alone. It records binary/module hashes,
settings, before/after state/cycles, admission receipts and exact raw/gzip trace
hashes, and leaves instance/server alive. It is a diagnostic prefix, not a full
Heavy16 measurement. The alternative `profile-instance-step.py` mutates a
selected existing instance by one drainage round; reserve it for an explicitly
owned diagnostic instance, never a completed frozen qualification instance.

For a flat ranking:

```sh
python3 rrt/tools/summarize-charge-profile.py \
  /dev/shm/tripwire-r3-20261030/control-profile-drain8/trace.json.gz \
  --wasm=/dev/shm/tripwire-opt-20261030/combined-artifacts/reactor_cell.wasm \
  --output=/dev/shm/tripwire-r3-20261030/control-profile-drain8/flat.json
```

Inspect the actual captured entry roles before calling a profile representative.
Require exact supported installed module hashes, `ledger.reconciled`, matching
static detail totals, module dictionary availability/origin-map flags and each
independent detail-truncation flag. Keep unmapped runtime/API/page origins
visible and avoid adding inclusive stacks to exclusive charges. The helper's
flat ranking alone does not prove all dictionary/stack/page details complete.
Compare the same prefix with profiling off for guest instructions, outcomes,
page sets, state and slice boundaries before relying on diagnostic accounting;
host capture overhead remains a separate quantity.

The frozen explain supports optional fresh-server settings
`--instruction-profile-max-origin-ranges 1048576`
and `--memory-access-trace-limit-mib 256` if the default 262,144 origin ranges or
64 MiB retention budget proves insufficient. Set these before loading/compiling
the diagnostic module. A shorter window does not repair a truncated module map.
An existing complete Heavy trace with no instruction dictionary cannot be
retrofitted into a source profile; a new capture is required.

If exact Rust lines/inline frames are needed after flat ranking, the canonical
builder supports `rrt/tools/build.py --debug-artifacts` and preserves optimized
DWARF, transform origins and hashed source sidecars. It retains release
optimization/LTO/panic behavior and strips debug sections before preparation.
It also changes the compiler/ABI class: fresh install that artifact and qualify
it separately unless complete deployed-byte equality is proved. Never join
approximate debug origins to the older 89c6 artifact.

Current local IC source is `49a94778d9aff90139cadc4f9c14b98b2aae42a4`.
Its `rs/embedders/src/wasm_executor.rs` uses a distinct profiling embedder/cache
and `rs/embedders/src/wasmtime_embedder/profiling.rs` has independent bounded
stack/page collectors. This supports tooling research only; the frozen binary's
embedded explain and newly captured trace remain the runtime evidence.
