# Independent read-only graph review — 2026-10-23

Reviewed optimized source at `pma/3ec72916`, `pages/ca48ea42`,
`delta/8ade22ee`, `algorithms/e2efa69b`, current policy draft and fixture
`harness/a1055fe3`. Read repository instructions, the shared brief and current
Minima/convention/upgrade/build/test/benchmark/profiling guides. No builds or
tests were run by this reviewer. No source or protected artifacts were changed.

## Policy evidence and qualification limits

The same-checkout discovery finding is **resolved**. Independently checked
`source-policy-freshness-2/results.json` and
`source-policy-freshness-3/results.json`: each contains 53 actual compiled-binary
comparisons (55 Cargo commands including metadata and lock generation), all
equal to the independently expected digest. Each run includes old-mtime
same-path unreferenced-file edit, file addition, directory addition, deletion,
file rename and directory rename. The input receipts change only the intended
names/content; baseline and repeat use the identical checkout path. The runner
resets file and directory mtimes to 1,600,000,000 after each mutation. Preserved
final B inputs retain that timestamp. Neither result has a failure marker.

Recomputed the preserved baseline digests directly from file bytes using the
domain and length-framed relative names: v2 `a29a024753fab78f…`, v3
`dbe3041a96bbd4d8…`. The v3 macro tracks one `src` directory plus the enumerated
files and manifest. Its 18 unchanged repeats rebuild only the consumer, keep the
macro crate fresh and take 0.172–0.179 seconds (median 0.174) in this tiny fixture.
The pinned compiler's `Is a directory` checksum limitation remains an explicit,
intentional build-time cost; it is no longer an unexplained acceptance gap.
Those fixture timings do not establish full Minima warm-build cost.

Final policy commit `bd94a80f` differs from the preserved v3 macro only by one
rustfmt line wrap. The macro hashes its own implementation, so that formatting
still changes the policy bytes. **Exact-final-source freshness is now resolved
by v4:** `source-policy-freshness-4/results.json` has 53 matching compiled rows,
no failure marker, and the preserved macro is byte-for-byte equal to the final
source (SHA `6523f5e55e146db37ed7b912a02fbe1c47f6da27deb1f2562d7aba170c759c09`).
Do not relabel a v2/v3 digest as that committed source's digest.

The new macro hashes its own implementation and manifest plus the caller's
manifest and recursive Rust source, with relative names, lengths and a domain.
That framing is coherent by inspection. Other SDK build-script source policies
retain their separate freshness exposure; this change cannot support a global
SDK freshness claim. Actual IC/lifecycle acceptance is owned by the measurement
agent and was pending during this review. This remains a qualification limit,
not an unresolved same-checkout freshness finding.

## Tricky boundaries checked

- `pages.rs:65–94`: packed paths preserve all address bits above the checked
  4 KiB alignment, use eight disjoint low bits for indices at most 202, and
  separate bits 8/9 for multiple/full predicates. Every consumer uses the
  decoded address/index or the required predicate. The source includes exhaustive
  valid index/count tests over low and high addresses.
- `pages.rs:697–1224`: split overflow, exact upper fences, keep-left sibling
  merges, next/previous leaf repair and root collapse are internally consistent.
  The four-byte inline weight write targets directory offset 28; slab/tree
  weight replacement uses fixed-edge offset 12. Both enabled orientations use
  the same operation and preserve prior-weight checks.
- `pma.rs:379–426,510–866`: cached child maxima and last-child flags remain
  valid above the exclusively borrowed modified subtree. Fence propagation stops
  correctly at an unchanged maximum or a non-last child. Suffix edits preserve
  the unchanged prefix; an end deletion writes only the count. Split, sibling
  redistribution, merge and root-collapse paths retain correct parent slots.
  Bulk construction derives child maxima from balanced input intervals and
  preserves the one-third non-root occupancy needed by later mutations.
- `delta.rs:131–178,573–754,820–1010`: tagged direction uses an unused alignment
  bit without losing the branch tag. `MaybeUninit` reads only the occupied Copy
  prefix. Cached successor/repair frames are valid under exclusive mutation;
  repair's early stop preserves subtree pointer and height, which is sufficient
  for all higher cached branches. Outgoing and incoming preflight paths own
  distinct tree nodes even though their pool pages share the graph owner.
- `algorithms.rs`: reflexive BFS validates vertices and limits first; stale
  identity/revision/domain and provider checks precede terminal/zero-budget
  paths. Probes and transitions consume work separately. Saved batches survive
  pauses; capacity/edge/work stops remain inconclusive. The domain clamp cannot
  overfill the queue because exact visited membership admits each valid vertex
  once. Intersections preserve both weights and use `(relation,target)` identity.

No concrete graph correctness blocker was found in these paths. This is source
review, not a substitute for the build owner's existing oracle suites or the
pending actual IC KEEP/rollback checks.

## Measurement and documentation limits checked

The fixture keeps complete replicated instructions (including page fees), body
Counter0 intervals, cycles and optional provider traffic separate. Comparison
checks exact requests and logical replies, including bounded BFS progress;
terminal BFS rows remain explicit. Setup includes sorting/build/reverse work,
and the separate packed bulk API does not replace the common scalar population.

Keep total scratch/storage accounting explicit: BFS retains visited capacity,
the full queue capacity and a 4,096-byte batch in addition to its descriptor;
the logical bound is `48*min(vertex_count,max_visited)+4096` before allocator
rounding. Delta reverse preflight can simultaneously hold two 3,848-byte paths
and two 512-byte leaves, plus merge scratch and ordinary call stack. Provider
traffic rows' workspace bytes alone are not either operation's total scratch.
Collection overflow directories, shared Root metadata and whole-block rounding
are separate from `size_of::<Graph>()`.

The guide correctly leaves external record existence/generation checks with the
record owner. GRAIL, SCC maintenance and two-hop labels are explicitly deferred;
ordinary neighbor intersection is not represented as a reachability index.

## IC source and accounting audit

Rehashed `/home/devbox/.local/bin/pocket-ic`: it exactly matches USER binary
`360cc26cccf9d90d38070ed8d7104f4b4a2ca4e586b197af6f1cdd47e9c9fd67`.
`pocket-ic-user-explain.json` matches recorded file SHA `fc08a84f…` and embedded
catalog `a83f8328…`. All eight current read-only IC helper/configuration files
match `ic-source-audit.json`. Seven selected stable API, path-decision and
heap/stable memory-debit rule snippets are present verbatim in those matching
source files. This supports reuse of that USER pricing audit; it does not
qualify the distinct historical `2e1dae35…` binary as current source.

The source confirms nonempty stable64 read/write API cost `20+length`, with a
zero-length return before that debit. A direct read requires every covered
4 KiB source granule to be untouched; overlap selects native copying for the
whole span. Deterministic native tracking charges access and dirty separately,
once per 64 KiB region per physical execution: at the recorded default
5,000 instructions per OS page and 4 KiB OS pages, each event is 80,000.
Direct-path decisions have zero additional rule debit, while API/copy work and
destination heap charges remain. Repeated provider calls are not repeated
80,000-instruction fees. Effective run configuration and actual trace debits
still take precedence over a source-default calculation.

The first `ic-before-normal` attempt failed in host request encoding after
population, before any benchmark row. Its preserved population trace identifies
the exact USER binary, has no truncation/dropped executions and reports a
completed population update of 2,286,438 instructions with 1,120,000 actual heap
page instructions. Seven accessed plus seven dirty 64 KiB heap regions reconcile
that fee at the effective 5,000/4 KiB setting. A separate observer query reports
337,659 instructions and 320,000 heap page instructions; it must remain separate.
These are failed-run diagnostics, not a qualified benchmark or a stable-page
fee decomposition.

Acceptance still needs complete successful replicated totals and reconciled
profile ledgers, with real heap and stable page charges separated from body
intervals/provider traffic. The fixture's shared profile validator checks those
category sums, rule sums and page-charge sums; partial stack attribution remains
explicitly separate from ledger completeness.

Two completed profiles from `ic-before-normal-final` now provide that accounting
evidence for their exact earlier artifact, before the later admission failure:

| CSR/sparse profile | Complete | Static | Dynamic | API | Stable API | Heap pages | Stable pages |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| lookup | 577,352 | 9,770 | 373 | 3,057 | 4,152 | 560,000 | 0 |
| hot scan | 580,567 | 8,513 | 4,545 | 3,357 | 4,152 | 560,000 | 0 |

Independently reconciled each category total, block sum, rule sum and heap/stable
page-charge sum to the execution total. Both have zero unexplained work, no
trace/profile/page/stack truncation and the exact USER binary. Each records
seven actual 80,000-instruction heap events and direct stable reads, rather than
an inferred provider-read fee. Effective runtime values are 5,000 page overhead,
4,096 OS-page bytes and 65,536 Wasm-page bytes. These completed records remain
useful failed-run diagnostics; they do not qualify a later rebuilt artifact.

## Fixture boundary failures and fixes

`ic-before-normal/failure.json` reports `Error: wire value` in
`validateGraph -> actor.neighbors -> encodeWireArgs`. The harness's initial
`oracles.mjs` `option`/`apiKey` and literal `[]` call sites use Candid-style
options. The actual generated Wire runtime (`typescript/runtime.mjs:230`)
requires `null` for None and `{some: payload}` for Some, and decodes that same
shape. Fix request helpers/call sites and make `scalar()` unwrap `some` while
preserving zero for previous weights and BFS distances. A host test must encode
these calls through the real Wire descriptor/runtime; oracle-only tests miss
this boundary. **Resolved by the corrected immutable host harness `d01a3320`:**
the next actual IC attempt completed 26 rows, four profiles and twelve lifecycle
assertions before reaching a separate bulk-admission limit. A descriptor/runtime
option boundary test is present. No graph-code failure was established by the
initial host error.

The later `ic-before-normal-final/failure.json` reports the dense-ish `freeze`
call rejected by `invalid or excessive Wire arguments` before business decoding.
That artifact admitted only 4 MiB of conservative native visitor allocation.
The decoder charges visited value sizes at eight times their width, so this
was insufficient for the advertised finite graph-build bound. The frozen
fixture source now uses a 64 MiB allocation allowance and 1,048,576 nodes,
while retaining the existing 65,536-edge and 2 MiB encoded-byte bounds. It adds
a maximum-width 65,536-edge encode/decode test plus insufficient-budget checks.
That addresses the source-level cause; actual IC admission on the rebuilt
artifact remains the build owner's qualification step. The failed attempt and
completed earlier rows/profiles must retain their original artifact scope.

## Other SDK policy expectations, frozen source `integration/52bc24d7`

Derived these without Cargo or reading a live shared target, using each
generator's exact declared input order and framing. Expected constants require
comparison with the build owner's snapshot of the outputs actually used.

| Owner / constant | Expected SHA-256 |
| --- | --- |
| ordinary Collections / `COLLECTIONS_POLICY` | `5ba089f418808f8b46d0cb5832595e4dbc93eeefccc2ca493361d05ea51a27cf` |
| Nyxus / `ALLOCATOR_POLICY` | `94c7ec70533c7ef4fc31d290c09e089531d7374683287fe90651f811704781d8` |
| Hylix / `HYLIX_POLICY` | `26504cf48049b04b8e268676c46ec88c963b548e2e39a75bc68cfae97fbb83e3` |
| Store / `MODULE_POLICY` | `827efa4b81af39e7a977491eebf1dc28d103a8fa5e59aa6bc67417aa5205a817` |
| engine Minima / `MINIMA_POLICY` | `0ead84a79c545fddb698aa49774bc51e23709b78a249af6465586b93b5ee30a7` |

All five constants match the native and Wasm outputs selected by BEFORE primary's
actual dep-info. The fourteen preserved output file hashes also match across
primary, reject and IO companions. Thus the ten source-only comparisons pass
for all three companions, without reading their live shared Cargo target.

Independently recomputed the compiler classes from the pinned rustc version and
binary, driver, two LLVM files, all 3,667 standard-library source files, exact
SDK recipe and target/flags. They match both selected primary outputs:

| Target / `COMPILER_SOURCE_CLASS` | Expected and used value |
| --- | --- |
| native | `3827fc6b6ec224a0d431ac23428b570f3e855a8cc54d476dd8ac6912ed8fd79e` |
| Wasm64 | `a988e0ae751078f8914c583da268cc514e870840b74a50a4a9a1b6b410c67135` |

Twelve of fourteen constants are therefore independently verified per companion.
Wire additionally hashes sorted `CARGO_CFG_*` and `CARGO_FEATURE_*` values. Its
source-prefix hash was reconstructed, but the full Cargo-normalized cfg set has
not been independently established. Used Wire values are native `64c4ef077d76…`
and Wasm `47350434ef6a…`, equal across all companions. This is a configuration
audit limitation, not established stale Wire evidence. The preserved run-script
fingerprints confirm the actual encoded flags; their `CARGO_CFG_*` rerun entries
are null because those track the parent environment, not Cargo's injected cfg.

Timers/executor `build.rs` files are dummy `links` scripts, not source-policy
generators. A matched output audit qualifies these artifacts' constants only;
it does not repair the other generators' freshness behavior.

## Native Nyxus graph baseline dependency-policy audit

Reviewed the twelve actual used native/Wasm snapshots in
`nyxus-results/baseline-reject-v2/used-policies` at the experiment owner's request.
Every snapshot length and SHA matches its manifest. Recomputed the four source
policies directly from the primary canonical source archive
`baseline-primary-v2/nyxus-graph-canister.source-archive.json.gz`, commit
`c0cf86d62758ff0f90e3b1aad3fa65408b3c8347`; all eight target-specific constants
match the ordinary Collections/Nyxus/Hylix/Store values above.

All eight archived SDK compiler-class recipe files match the independently
qualified recipe, and the primary/reject build receipts use the same pinned
compiler, exact Wasm flags and non-debug setting. Both compiler classes match
the independently computed values above. Thus **ten of twelve Nyxus baseline
dependency constants pass the independent source/compiler audit**.

The remaining two Wire values equal the Minima BEFORE values. Recomputed the
19-file archived Wire source prefix `c766ce263359cd2d…`; the same exact Cargo cfg
audit limitation remains. This does not establish stale Wire, does not prove a
global SDK freshness fix and does not independently qualify Nyxus graph logic,
its guest package policy or performance results.
