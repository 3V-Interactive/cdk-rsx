# RRts immutable carrier materialization diagnostic

Isolated on `3e3215de`. This measures repetition before proposing any decoded
cache. Production caches, carrier layouts, owning edges and payload semantics
are unchanged. SharedCell and other mutable stable carriers are excluded.

The selected-removal source profile identifies 7,877 physical cold OnceCell
function entries across ten functions in executor sequence 1. Their exclusive
static/bulk attribution is 4,148,936 instructions, excluding separately charged
callees. These are function entries, not unique allocation identities or repeated
decodes, and not whole-Heavy16 coverage. The exact installed debug Wasm is
`061798733aca4bd813908dcebfcf68948324d2da055423c174de3e74ab799c30`.
Raw source/trace evidence and independent derivation remain under
`rrt/tmp/hylix-round2-20261021/selected-main-removal-profile/`.

With RRts `instruction-profile` enabled, the existing `instruction_profile`
query's Snapshot adds `payload_repetition`. Probes execute inside the actual
cold initializers of Bytes, Rc, Payload and SharedSlice. Same-alias cache hits
are counted separately. SharedSlice<u8>::to_transient and final Rc<T> retirement
decode use independent categories and cannot populate the cold category's seen
identities. No counter is inferred from snapshot construction or carrier decode.
Attempts are counted on entering these paths; native caught panics can leave
attempts without success, while ordinary IC rollback also rolls back counters.
The feature-on query has a new Wire schema: use its freshly generated descriptor
and matching typed helper, rather than an older profiling Snapshot decoder.

The physical identity is full `context_id()` plus Block offset/generation,
start/length and carrier family/category. Different frames/providers, reused
allocation generations and encoded extents cannot alias. Generic type names
are bounded descriptive labels only, never certified typed identities or a
future memoization contract. No new public 'static bounds or engine API are
introduced. In particular, independently decoded Payload<Cell<_>> aliases must
keep independent native mutations; repeated physical reads do not establish
that their decoded objects can share safely.

A fixed 8,192-slot open-addressed table admits at most 4,096 identities per
context. Full 64-bit context stamps invalidate old entries without sweeping or
retaining any owner. A bounded 32-label table groups observations descriptively.
Window totals start at module initialization; the query reads them without
changing context. Before/after query deltas can bound an execution interval.
Snapshot `contexts` counts observed context transitions containing a record or
cache-hit event; it does not count every Store frame or physical IC execution.
No explicit clock, provider access, decoded value, raw pointer or owning edge is
stored by the observer. Snapshot reports its exact State size and capacity.

Counters distinguish total attempts/encoded bytes, admitted identities,
repeated attempts, distinct repeated identities, repeated encoded bytes,
out-of-context attempts and untracked overflow attempts. Known tracked repeats
still count after capacity is reached. Unknown identities are not presumed
unique or nonrepeated: repetition totals are lower bounds after overflow or
out-of-context attempts. Label overflow is independent and explicit. u64
counters saturate without trapping and expose a conservative saturation flag.

The `hylix-profile` module owns all observer state. Every carrier probe and the
query extension has a feature gate, so ordinary builds contain no observer calls,
state, labels or extra carrier fields. Source-text carrier certificates still
change normally; this is not a promise of byte-identical artifacts. Diagnostic
hash-table work, metadata pages and counter instructions distort timing; this
artifact cannot establish ordinary workload performance or cache savings.

Native checks exercise same-alias/two-alias behavior in all four families,
frame/provider separation, generation reuse, full 64-bit context IDs, distinct
extent/family/category keys, overflow, out-of-context attempts, bounded labels,
retirement/direct-buffer separation and preserved Payload interior mutability.
Feature-off and profiling RRts suites, bench all-target checks, locked/offline
SDK/RRT/RRts metadata and builder CLIs are captured under
`rrt/tmp/hylix-round3-20261021/payload-repetition/` using the NativeA lease.
This lane does not build canonical Wasm or run PocketIC/Heavy16.

Native gate PASS: ordinary RRts 139 checks (134 native, five docs), profiling RRts
149 (144 native, five docs), and both bench all-target checks. No failed or
ignored checks; all five source guards match. Full metadata resolves 138 SDK,
180 RRT and 175 RRts packages; all three builder CLIs pass. Ordinary common
LLVM IR contains no observer symbols (1,456,897 bytes,
SHA `cfb7be33eb374a6645fa38b858f373c883c96f5e55fef3488812babc378204a0`).
Independent source review passes. NativeA is released. An actual diagnostic
capture is still needed to establish within-frame repetition.
