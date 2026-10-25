# IC review of structural codec changes

Research and review on 2026-10-17, following acceptance of the map-state sharing
candidate. This note separates observed source behavior, candidate designs and
measurement requirements. It does not establish results for candidates whose
Wasm and instruction runs have not completed.

The platform reference remains PocketIC 16.0.0, binary SHA-256
`69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792`, based on
IC revision `fc21803c3c3a8dd452b3b58b959751c41fecb89c`. The [limits note](../ic-limits.md)
records that identity, code-size accounting and metering sources. Current IC
master is not substituted for the measured release.

## What the earlier measurements justify

The accepted map-only candidate reduced the prepared 128-schema module from
10,413,682 to 8,732,806 bytes. Its measured decoding counts declined slightly
and encoding counts were identical at every paired sample. Moving the very hot
`unroll_type` and `add_cost` helpers out of line reduced size further, but raised
warm decoding cost by 0.21–5.22% in the three measured payload shapes. That
tradeoff supports sharing larger type-independent preparation while retaining
small hot checks where inlining helps.

The [symbol attribution](attribution.md) identifies two large sources of repeated
code: generic decoder/visitor bodies and derived `_ty` construction. It does not
show that tiny value-serialization wrappers are the principal source of growth.
The most promising larger changes remove repeated work or replace repeated
constructor code with compact descriptors; code outlining alone cannot promise
a runtime improvement.

## Combined structural candidate: measured result

The combined descriptor, immutable-label, type-ordering, serializer lookup and
generic visitor-boundary changes measured 7,420,659 prepared bytes, down 28.74%
from the original 10,413,682-byte fixture. Replica-accounted code fell from
9,328,357 to 5,895,427 bytes, a 36.80% reduction. Deterministic gzip output fell
from 1,453,065 to 454,998 bytes. The feature-off artifact's SHA-256 is
`f27da74ade28a4e61615e3c0da1146a20b0ba290f27d40ce0935318b05c97e34`;
it installed and passed the sample endpoint roundtrips on PocketIC 16.0.0.
These are combined effects, not isolated attribution to any one change.

The separate instrumented artifact has SHA-256
`97ac2ab4a3ec0495474943414171497a77df0ffdc364132ae7a1504b2534f661`.
The [paired comparison](../evidence/structural-comparison.json)
checks exact payload/reply bytes, source inputs, compiler settings, canister
hashes and the measured PocketIC binary. All 36 calls roundtripped exactly;
endpoint positions 1, 65 and 127 produced identical traces. They are placement
controls for three payload shapes, not nine independent workloads.

| Payload | First decode | Warm decode median | First encode | Warm encode median |
| --- | ---: | ---: | ---: | ---: |
| 726-byte record | +5.86% | −3.00% | −23.24% | −8.77% |
| 10,770-byte repeated records | −17.87% | −21.14% | −12.17% | −5.02% |
| 99,006-byte vector/blob | +1.04% | −0.40% | −10.32% | −4.46% |

Every warmed decoding sample and every encoding sample improved against the
matched original sample. The first decoding call regressed by 75,859 instructions
for the small payload and 83,325 for the large vector/blob. These regressions must
remain visible alongside the warm gains. Counter deltas include IC memory
tracking costs inside the measured interval; allocation/layout tracing was not
captured, so proximity to an 80,000-instruction tracking-region charge does not
establish that as their cause. The adjacent-counter control remains 200 and is
not subtracted. These are codec intervals, not total endpoint instruction costs.

The plain `name` custom section grew to 1,140,955 bytes, while data reached
311,320 bytes and `heap_base` reached 1,360,464. Plain name metadata does not count
against the replica's 1 MiB exported `icp:` metadata limit. The static layout
still has 736,688 bytes before the SDK's 2 MiB boundary. Defined functions number
6,440, below the measured release's 50,000 limit. Neither this artifact nor the
original 10.4 MB artifact demonstrated an IC installation rejection.

The host runner's earlier cache-policy explanation was corrected without
changing the canister counter helper or call protocol. `compare.py` permits only
the recorded old/new host-runner hash pair and the exact old/new metadata strings;
all other instrumentation fields must match. Preserved historical receipts were
not rewritten.

## Correction: encoding clears the type environment

In the pinned upstream Candid source, [`IDLBuilder::new`](../vendor/candid/src/ser.rs)
calls `types::internal::env_clear()`. That function clears `ENV` and `DOC_ENV`;
it does not clear the separate `ID` or `NAME` maps in
[`types/internal.rs`](../vendor/candid/src/types/internal.rs). The builder then
calls `T::ty()`, constructs its own `TypeSerialize` table and serializes values.

Consequently, the original encoder reconstructs its Rust type graph and encoded
wire header on each new builder. The earlier interpretation that an echo's
decoder warms the following encoder's graph was wrong. That wording remains in
preserved baseline receipt metadata as a historical labeling error; it does not
alter the counter boundaries, payloads or measured numbers. Keep first-update
and repeated-update observations separate because other caches and allocation
state still differ.

The existing clear has a correctness rationale: recursive graph memoization can
produce different equivalent representations depending on construction order.
Do not remove it as an incidental cache optimization. A cache should retain a
complete independently constructed result, or use a representation whose
recursive-node identity and construction rules are explicitly defined.

## Shared composite decoder preparation: rejected size screen

The preparation-helper candidate measured 8,696,315 total bytes but 7,851,344
replica code bytes: 36,491 fewer file bytes and 81,009 more code bytes than the
accepted map candidate. It was discarded without an instruction measurement.
A smaller file did not establish a smaller code section here.

The reviewed decoder candidate at `de.rs` SHA-256
`c2b81dc83e7f577a3f3a30fabab069ed6e35e7b241e9adc6f1c8c9fd646d97b4`
extracts struct, sequence, map and enum setup into nongeneric helpers. It keeps
the existing `Style` and primitive-vector access representations and leaves
the recursion guards in the generic visitor methods.

The source review found no change to quota order, selected-variant matching,
type tracing or fast-path selection. Primitive-vector cursor advancement still
uses the actual consumed offset after the visitor, including visitor errors.
Map cleanup and `Compound::drop` retain their flag-reset behavior. Preparation
must not introduce a guard that expires before recursive visitor execution.

Useful targeted gates are early-return/error primitive-vector visitors, nested
text-key and bignum maps followed by ordinary fields, missing and extra record
fields, unknown/out-of-range variants, and recursive structures. Preserve the
current value-directed variant check; replacing it with a stricter full-variant
subtype check would change accepted inputs.

## Avoid allocating each field identifier

The original `deserialize_identifier` copies every named label with
`name.to_string()` before calling `visit_string`. A derived Serde field visitor
only needs to compare that spelling. Calling `visit_str(name)` can remove that
copy and its allocation while retaining the same `name.len()` quota charge and
the existing `field_name.take()` order.

This is supported by Serde's visitor contract, not an assumption that all custom
visitors resemble derives. Serde requires an implementation of `visit_string`
to also handle `visit_str`; the transient form is specifically intended to let
deserializers avoid copies. Candid's `IDLValueVisitor` implements both methods.
Use the transient lifetime, not `visit_borrowed_str`, because the label is not
proven to outlive the deserializer's input lifetime.
[Serde 1.0.229 visitor contract](https://docs.rs/serde/1.0.229/serde/de/trait.Visitor.html#method.visit_str)

Its potential benefit scales with
visited fields, not payload bytes, making the repeated-record workload useful.
It may also reduce allocation-related IC tracking work; count that as part of
the actual measured result, without assigning a fixed saving per allocation.

The subsequent combined candidate instead retains the original composite bodies
and places `inline(never)` on the generic option, sequence, map, struct and enum
visitor entrypoints. This directly limits nested visitor inlining. Its decoder
source at SHA-256
`b692ff30877077894d7d923347351bf1bb8ec5a52a3ef2d7bbc72fde1fea5e65`
also uses transient field names and reuses the existing immutable named label
for typed variants. Numeric and untyped variant formatting retain their original
behavior. Source review found the same guard scopes, quota order and type checks.
The combined result cannot isolate the contribution of each of these changes.

## Compact expected-type descriptors and cached label ids

The measured descriptor design retains Candid's current `Type` graph and Knot
semantics. Derives emit small static descriptors and a shared nongeneric builder
materializes the existing fields, labels and child types in the same order.
This targets repeated constructor code without replacing the value serializer
or relying on unchecked incoming types. Sharing `CandidType::ty` memo bookkeeping
with small per-type callbacks can prevent function-pointer descriptors from
retaining another large copy of generic setup for each child type.

Caching a label's numeric Candid id alongside its immutable spelling removes
repeated string hashing during field comparisons. Keep the spelling and cached
id immutable together. Preserve equality, ordering and hashing by numeric id,
including equality between a named label and an equivalent numeric label; keep
the original spelling/variant for visitors and diagnostics. Constructors should
establish the id invariant once, with derive-known facts computed at build time.

Qualification should include renamed and Unicode labels, named/numeric id
equivalence, tuples, recursive and mutually recursive types, generic wrappers,
and matching encoded bytes/type descriptions. Preserve construction order rather
than assuming all equivalent recursive representations serialize identically.

Static descriptors trade some code for data and indirect calls. Record data
bytes and `heap_base` as well as code bytes: the SDK's static boundary is 2 MiB,
including its 1 MiB stack. The accepted map artifact has `heap_base=1,239,376`,
leaving 857,776 bytes before that separate boundary. A smaller code section does
not prove that this static-memory requirement still passes.

## Skip structural comparison for the same immutable type node

`Type` currently derives ordering through `Rc<TypeInner>`. The pinned compiler's
`alloc/src/rcs/rc.rs:2964` implements `Rc::cmp` by comparing the inner values,
without checking whether the two pointers identify the same allocation. This
was checked in the workspace-local `nightly-2026-10-15` Rust source, rather than
in the older installed toolchain's differently located `alloc/src/rc.rs`.

For the immutable, reflexively ordered `TypeInner` graph, a manual `Type::cmp`
can return `Equal` immediately when `Rc::ptr_eq` is true and otherwise perform
the existing inner structural comparison. `PartialOrd` should delegate to this
total comparison. This changes neither distinct-node ordering nor type identity,
and needs no cache population or lifetime policy. It can avoid traversing a
shared nested type repeatedly during `TypeSerialize` ordered-map lookups.

The immutable-node reflexivity proof establishes the shortcut; an artificial
test that repeats the pointer-check implementation would add little. Existing
recursive encoded-byte/type-description checks are useful integration gates.
The pointer check adds a small branch for nonidentical nodes; actual IC counts
determine its net benefit. It is included in the measured combined structural
candidate above; that measurement does not isolate its contribution.

The combined serializer candidate also tests primitives and recursive Knots
before searching `TypeSerialize::type_map`. These kinds never occupy their own
table entries, so the previous search and reference clone were unnecessary.
`Var` is explicitly excluded from the early check because `is_primitive(Var)`
panics; variables retain the existing lookup, recursive resolution and primitive
check. This preserves table construction order and accepted headers.

## Shared preparation plus typed primitive access: measured tradeoff

The next decoder screen restores the four shared preparation helpers while
retaining the five generic `inline(never)` visitor boundaries. It also moves
the primitive-vector type dispatch outside the element loop. The reviewed
staged combined decoder source has SHA-256
`b998fc3d598b4377b565e0bb15ceed5369eeaf1b156d846bb610d7b6ddc7bd60`.
The active source is
`645d2683ccd24f245a1daf9c951f888e341be3ca9dba49249b8a7d6fa680b57d`;
its only differences from that staged file are `inline` annotations on the
boolean and macro-generated numeric `FixedPrimitive::read` methods.
This combination differs from the rejected preparation-only screen. Its completed
screen produced 8,946,006 prepared bytes and 6,411,370 replica code bytes: 1,525,347
more file bytes and 515,943 more code bytes than the structural candidate.
The whole-vector visitor specializations increased code despite sharing setup.

Private typed primitive access uses a constant element width and one fixed read
operation. The preparation helper retains full-vector quota charging, checked
byte-length multiplication and span bounds. Per-element state advances before
the seed/error as before, boolean bytes still require zero or one, numeric reads
preserve bits, newtype compatibility stays in place, and the cursor advances by
actual visitor consumption even on an error. Recursion guards remain outside
preparation and live through the visitor; compound cleanup remains unchanged.

The correctness review found no semantic blocker. The performance risk is real:
eleven typed visitor arms may retain more visitor specializations. A fixed-width
inner loop can remove repeated dynamic dispatch, but only the Wasm artifact and
actual IC counters can establish whether that outweighs additional code and
setup. The 28 native contracts and six dynamic-value tests passed for that
source. They cover all eleven primitive types, nested newtypes, quota boundaries,
visitor short-circuit/error behavior and following arguments.

The [paired compact comparison](../evidence/compact-comparison.json)
found a real vector-loop gain: warm large-vector decoding fell 28.74% from the
original baseline, versus 0.40% for structural. Warm small/repeated decoding fell
3.02%/21.27%; encoding traces were identical to structural at every paired sample.
The extra code therefore buys speed, but is not an across-the-board size win.

The next staged replacement uses one `PrimitiveVecAccess` and one primitive
element deserializer, with a direct matching scalar method and an ordinary
wire-type visitor fallback. It avoids eleven whole-vector visitor types. The
reviewed staged source is
`036c8cc62046ef45ab66f14e1b3b8b0132ffbe10fd0a7a513443a7d0f40fefb1`.
Boolean validation remains before even an ignoring seed; numeric reads stay
within the prepared span; requested-type mismatches preserve Serde conversion
behavior; newtype recursion, binary mode and actual cursor advancement remain.
Its feature-off size screen completed at 6,279,644 prepared bytes and 4,999,656
replica-accounted code bytes; gzip is 431,532 bytes. The artifact SHA-256 is
`120bc93c0e7739e2b2535aa22d736f8737fe4751759d6744de72fbe09360e95e`.
It installed and passed endpoint roundtrips, the 28 native contracts and six
dynamic-value tests. Its code is 895,771 bytes smaller than structural and
1,411,714 bytes smaller than the whole-vector specialization. The corresponding
instruction comparison subsequently found warm decode changes of −3.04%, −21.37%
and −15.09% for small, repeated-record and large-vector payloads, respectively.
Encoding traces remain identical to structural. Thus this smaller representation
retains roughly half the whole-vector candidate's large-vector improvement.

## Typed encoded-header cache: warm-path screen

This design was initially deferred. The user subsequently prioritized warmed
calls and explicitly accepted moving work to first use, so the complete-header
cache is now implemented in the experimental candidate. Its matched IC
instruction comparison is recorded below, together with the eligibility and
query-state limits.

A header cache for a statically known argument tuple could remove repeated type
graph construction and `TypeSerialize` work from successful cache hits while
leaving value serialization unchanged. Build a complete header using a fresh
environment, retain it under the tuple's type identity, and release cache borrows
before invoking user-controlled type or serialization callbacks. A failed value
serialization must not leave an in-progress header entry or a live cache borrow.

Cache eligibility needs an explicit boundary. Public `ArgumentEncoder`
implementations can emit value-dependent argument counts and types; a Rust
type id alone does not establish a fixed header for that trait. The selected
design gives the trait a default uncached hook and opts its known tuple
implementations into caching using `TypeId::of::<Self>()`, rather than a
user-overridable `CandidType::id`. Ordinary dynamic builders stay uncached.

Cached tuples are explicitly qualified for stable compiled Candid schemas,
including any manual or nested `CandidType` implementations. An implementation
whose `_ty` depends on changing state must use an ordinary fresh `IDLBuilder`
instead. This requirement belongs on the cached API/hook as well as the experiment
documentation; the trait bound alone does not prove it. A proposed eligibility
audit through the default `ty` method would be incomplete for manual overrides
of that method, and recursive marker/const proofs can introduce cycles. The
experiment chooses the explicit schema contract rather than claiming either
incomplete mechanism as a proof.

Tests should cover zero/multiple arguments, changing tuple values, tuple-order
changes, recursive/mutually recursive types, nested/reentrant encoding, errors
followed by retry and explicit non-cacheable custom encoders. Compare cache-hit
and fresh-builder bytes. Cache entries must be keyed by compiled types, not
arbitrary incoming wire schemas, so remote input cannot create unbounded keys.

IC query-side writes are discarded. A cache populated only during a query does
not become warm for the next independent query; a committed initialization or
update can prewarm it. Therefore update-only warm-cache measurements cannot
establish the same gain for a query-only service. Record first population and
cache hits separately, and label whether an initialization/update established
the cached state. The [IC interface specification](https://docs.internetcomputer.org/references/ic-interface-spec/#nomenclature)
defines the discard behavior.

Header caching also changes retained transient-heap state and may change which
type graph remains in `ENV` before the next decode. Compare both codec intervals,
not just encode, and inspect cache growth across distinct endpoint types. More
heap residency is a tradeoff, not free storage.

In particular, cache hits skip the old environment clear. After headers for
many endpoints are populated, a second sweep can retain all their expected type
graphs as decoding adds each one. The old encoder usually left only its most
recent graph. Header byte counts alone therefore understate potential retained
heap. A same-canister first and repeated sweep through the 64 update endpoints
can observe population and residency separately from the existing timing runs,
which install a fresh canister for each method and payload.

## Exact parsed-wire-header reuse

A separately reviewed decoder candidate retains only the most recent validated
header, capped at 4,096 header bytes and 256 original table entries. An exact
current-input prefix match reuses its immutable `Rc<TypeEnv>` and argument types.
Stricter header/type-table limits fall back to the original parser; larger
schemas remain accepted through that uncached path. The ordinary header charge
of four times its byte length still applies on every decoder construction.

Only header facts are cached. The input cursor belongs to the current message;
gamma, value flags, subtype checks and value quotas remain fresh. Dynamic expected
type merges still use `Rc::make_mut`, isolating the cached table. An immutable
argument slice with an index replaces the shared queue, retaining top-level
argument advancement before value errors and cheap optional-backtracking copies.

Publication after complete header validation but before value success is safe:
malformed values never establish a cached value fact. Repeated truncated or
malformed values must still fail on a hit. Invalid headers are never published,
native retention remains bounded, and a trapping IC update rolls back its cache
mutation. Eight focused native tests passed according to the decoder agent;
native allocation/time results are not IC performance evidence.

The single-entry policy benefits consecutive calls with the same wire schema,
including different values under that header. Alternating endpoint schemas may
miss. A query can reuse committed state from a matching update; independent cold
queries cannot commit a new entry for later queries. Measure both cases.

The combined encoded-header cache, parsed-header cache and seed-boundary screen
has measured 6,503,155 feature-off module bytes and 4,921,372 replica code bytes,
with gzip at 440,269 bytes. Its artifact SHA-256 is
`ad51e789f3558196b4fc11c73e6f413d19d3b941a006b1274d756d898d3bc5cd`.
The size artifact installed and roundtripped, and the 28 native contracts plus
six dynamic-value checks passed. Data is 318,104 bytes, and `heap_base=1,367,328`
remains below the SDK static boundary. This is the predecessor size receipt;
the subsequent primitive-reader/error sharing and initial-type reuse have their
own final feature-off receipt below. These size results do not predict cache
costs.

The final reviewed cold-path changes share primitive fallback byte reads and
error formatting while retaining the direct matching scalar methods. The
fallback dispatch still calls the original visitor method for every wire type;
boolean prechecks, cursor advancement and quota charging are unchanged. This
path is cold for the ordinary typed fixture, but can be hot for dynamic values
or custom `deserialize_any` visitors. Such clients have correctness checks here,
not IC performance qualification. A separate constructor change reuses the first
validated argument type for initially unobserved placeholders, avoiding two
fresh `Unknown` allocations. Empty argument lists retain the original
placeholders and trailing-input diagnostics.

## Actual query qualification

The query probe returns a typed report containing the original echo reply
bytes and the two codec counters from the same query. It uses the unchanged
counter helpers; outer report encoding lies outside the measured intervals.
Queries before any update should each observe scratch sequence 1. After one
matching committed update, each query should observe sequence 2. This checks
that query-side cache and scratch writes are discarded, while an update can
establish reusable schema state. It does not turn repeated cold queries into
warm calls.

Vary the caller principal deterministically for every query sample, using the
same schedule across compared builds. The measured release's
[replica query-cache key](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/execution_environment/src/query_handler/query_cache.rs#L134)
includes the caller, as does PocketIC's
[operation identity](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/pocket_ic_server/src/pocket_ic.rs#L5381).
Distinct callers prevent a cached query result from masquerading as a new
execution without changing the codec payload or committed canister state.

The new registry baseline completed all 54 actual query samples and nine
matching updates. Each phase's three query samples had identical counters, and
every adjacent-counter control was 200. The comparison checks full fixture and
SDK source maps, build settings, actual Wasm/DID/input hashes, the deterministic
unique caller schedule, phases, scratch sequences and exact reply bytes. There
is no explanatory-source exception in this new matched query comparison.

The baseline already has instruction differences between fresh queries and
matching updates, so update counters are not substitutes for query counters.
Compare fresh-state queries, queries after a matching committed update, and warm
updates separately. Sums of the two codec intervals remain codec-only costs;
they exclude the endpoint body, transport and outer query-report encoding.

The registry's separate 64-schema residency sweep completed three passes with
exact roundtrips and a flat 277-page Wasm extent. This establishes no additional
linear-memory growth under that workload. The SDK reserves a fixed 14 MiB
transient allocator region within the initial extent, so flat status values do
not establish zero retained allocation or measure cache storage.

## Final matched size and runtime comparison

The [final feature-off size receipt](../evidence/optimized-size.json) records
6,015,471 prepared module bytes and 4,433,906 replica-accounted code bytes,
reductions of 42.23% and 52.47% from the original fixture. Gzip is 426,147 bytes,
70.67% smaller. The actual prepared artifact has SHA-256
`e5e2849ce3cd6f983135eed992af5cdd066c17d200c12166d0ea7f69d6ebca93`.
The review rehashed both raw and prepared artifacts and verified that gzip
decompresses to the exact prepared bytes. The [installation receipt](../evidence/optimized-install.json)
records successful chunked installation and exact plain query/update roundtrips
for endpoints 000, 064 and 127.

The [feature-off source receipt](../evidence/optimized-size-source.json) and
[instrumented source receipt](../evidence/optimized-instruction-source-receipt.json)
have identical complete Candid, derive, SDK and fixture source maps, compiler,
flags and release settings; only the instrumentation feature selection differs.
This pairs the size and runtime claims to the same codec revision. Data is
317,848 bytes, with `heap_base=1,367,072`, leaving 730,080 bytes before the SDK
static boundary. All 128 methods and 6,696 defined functions remain within the
measured replica limits. Plain name metadata is 1,190,252 bytes and remains
separate from the exported `icp:` metadata limit.

The [optimized query comparison](../evidence/optimized-query-comparison.json)
uses a new matched registry baseline and the same query/update harness. The
review independently rehashed both artifacts and their inputs, validated all
54 actual queries per revision, and recomputed the saved comparison exactly.
Both revisions passed all scratch-sequence and exact-reply checks, with adjacent
counter controls of 200 throughout. The optimized instrumented artifact is
`1386334994a51c6e5f4e0b723029debb6e8dc2540e69c5f2c5d0d4a773632e9e`;
its decoder source is
`cf9df1cd0bd4cff31c4748ac25613cde64c4237c7429755c0321b55f22d4be1d`.

All entries below are percentage reductions from the matched original Candid
baseline. Ranges cover endpoints 001, 065 and 127, which are placement/schema
controls for the same three workloads. They are not nine independent workloads.

| Actual query state and payload | Decode reduction | Encode reduction | Codec-interval sum reduction |
| --- | ---: | ---: | ---: |
| Fresh state, 726-byte small | 0.68% | 27.94% | 9.26% |
| Fresh state, 10,770-byte repeated records | 18.91% | 12.71% | 18.08% |
| Fresh state, 99,006-byte large vector/blob | 43.97% | 12.30% | 40.10% |
| After matching update, small | 55.71–62.96% | 94.70% | 70.10–74.67% |
| After matching update, repeated records | 28.92–29.98% | 44.06% | 31.01–31.92% |
| After matching update, large vector/blob | 53.42–54.45% | 57.30% | 53.89–54.80% |

Every sampled query decode and encode interval improved, including fresh-state
queries. Each phase's three query samples had identical counters because they
begin with the same committed state; the unique callers still force distinct
executions. Repeated fresh-state queries do not establish cache warmth.

The raw [update receipts](../evidence/optimized-instructions.json)
also passed an independent comparison of all 36 paired calls. Each candidate
decode and encode interval was lower than its matched baseline sample. Warm
medians across the three repeated updates were:

| Update payload | Decode reduction | Encode reduction |
| --- | ---: | ---: |
| Small | 55.45–62.74% | 94.68% |
| Repeated records | 28.61–29.66% | 37.43% |
| Large vector/blob | 52.82–53.82% | 49.68% |

Endpoint 001's candidate warm decode costs exactly 80,000 more instructions
than endpoints 065/127 for each payload, in both query and update protocols.
The cause was not traced. The spread is reported rather than assigned to page
tracking or type construction from its magnitude alone. Query/update costs also
differ; the query table uses actual query executions throughout.

The optimized candidate's separate 64-schema sweep also completed all three
passes with exact replies and the same flat 277-page extent as the registry
baseline. The fixed allocator-region caveat still applies. This experiment does
not quantify retained live bytes, isolated cache storage or the cost of
alternating schema-cache misses.

These are results for the combined experimental changes, not isolated effects
of each cache, annotation or graph representation. They measure the two codec
helper intervals, not complete endpoint instructions. Dynamic/custom-any
performance, arbitrary schemas and production traffic remain outside this
benchmark's performance coverage.

## Larger redesign boundary if these changes are insufficient

A future decoder could build a bounded adaptation plan once from the incoming
wire graph and the compiled expected schema, then reuse that plan for repeated
records/vector elements. That could avoid repeated type tracing, label matching
and reference-count traffic. It is broader than the current sharing patches:
record-width handling, missing optional fields, selected variants, service/func
references, optional subtype recovery and skipping work all need explicit plan
operations and error behavior.

Do not silently bypass the existing decoding/skipping quotas because a plan
performs fewer internal operations. Either preserve the established quota model
or qualify a deliberate replacement against malicious inputs, including bounded
header parsing and skipped-value work. Plan caches keyed by untrusted headers
need their own resource bound; static endpoint/schema caches have a different
trust boundary. This is an unimplemented direction, not a measured result or a
prerequisite for the current candidates.
