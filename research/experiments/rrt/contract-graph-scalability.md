# Contract graph compilation

The native Fourcans root exposed a build-time scalability problem. It attaches
seven typed workflow engines plus Reactor, Rechain and application memory. Its
foreign generic `ModuleRef<R>::CONTRACT` exceeded Rust's default const-evaluation
limit. This was compiler work, not canister startup or per-message work.

## Measured cause

The diagnostic in `rrt/tmp/graph-audit/` read the actual compiled descriptors for
the seven workflow carrier types. It mirrored traversal without SHA arithmetic.
The table covers a collection of root edges, not the complete application root;
it measures descriptor operations, not IC instructions or compile time.

| Descriptor set | Cache slots | Digest visits | Repeated ancestry visits | Subtree hashes | Linear cache comparisons | Refused insertions |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Seven engines and shared Takt runtime | 256 | 934 | 2,387 | 295 | 82,429 | 0 |
| Above plus Reactor and coordination | 256 | 1,266 | 2,528 | 394 | 165,834 | 84 |
| Above plus Reactor and coordination | 512 | 1,066 | 2,713 | 347 | 120,202 | 0 |

The old cache coupled its 256-entry capacity to the unrelated active-depth
limit. Every hit also recursively checked the entire reachable subgraph against
active ancestors, even for an acyclic graph. Increasing capacity alone reduced
rehashing but left that repeated walk and a linear search.

## Implemented traversal changes

The bounded cache now has 1,024 entries and 256 buckets. Existing local digest
bytes select a bucket; exact compiler type identity and representation select
an entry. Bucket collisions cannot merge types. Full-cache fallback still
computes the correct digest.

Each cached subtree records whether it contains recursion and its height.
Acyclic subgraphs reuse their digest directly: reaching an active ancestor would
itself imply a reachable cycle. Recursive subgraphs retain the ancestry check,
including the case where another member of a mutually recursive component is
already active. A cached subtree's height still participates in the 256-edge
limit. The existing 16,384-visit work bound remains enforced.

These changes preserve the hash algorithm and framing. They improved traversal
but were **not sufficient** for the complete Fourcans compilation: hashing the
large graph again inside a foreign generic constant still exceeded the limit.
A fixed SHA prefix experiment was also insufficient for a 300-node const stress
case and was not adopted.

## Reuse at the concrete module boundary

`ModuleRef<R>` and the internal `Versioned<R>` wrappers introduce no recursion
anchor. Their standalone hashes can therefore compose the already compiled
child contracts. Inserting an unanchored wrapper above a child shifts both ends
of every internal backreference equally, preserving its encoded distance.

`ContractGraph::contract_from_children` checks that the descriptor is unanchored
and has the expected child count. It runs the same memoized graph traversal with
SHA hashing disabled to enforce whole-graph depth and work bounds, then hashes
only the wrapper's existing local declaration and child digests. The complete
structural descriptor remains available to enclosing graphs; this does not
replace it with an opaque leaf or omit recursively reachable types.

This also respects a compiler distinction reproduced in small standalone
programs: an expensive concrete contract defined by the consuming crate can be
evaluated at that declaration, whereas repeating the traversal in an imported
generic associated constant is subject to the consuming crate's default lint.
Adding more narrow `allow` attributes to imported generic constants did not
solve that problem. No application-wide lint suppression was added.

## Encoded and native descriptor identities

The review found a separate correctness issue. A Rust record can derive both
`Persistent` and `Retained`, with different encoded and native declarations.
Both previously used `TypeId::of::<Self>()` as a traversal anchor. A mixed root
could then confuse their cache entries or treat the native declaration as an
encoded ancestor backreference.

Native descriptors now use `retained::graph_anchor<T>()`, a compiler-only marker
domain distinct from codec declarations. Both native contract and reference
graphs use it. Codec handles intentionally forwarding the exact native graph
keep that graph's native identity; unanchored collection wrappers remain
unanchored. Marker names and TypeIds are never hashed or persisted.

Hashes affected by the earlier conflation are deliberately corrected. Frozen
benchmark artifacts and their receipts retain their original source boundary;
no compatibility path preserves an incorrect prototype signature.

The recursive regression also exposed a redundant derive constraint:
`where Cell<Self>: Retained` on a concrete `Retained` record asks the trait solver
to prove `Self: Retained` before selecting its implementation. Concrete records
now rely on their generated field operations and eager validation to check
field eligibility. Generic records retain their inferred bounds.

## Qualification

Tests compare memoized traversal with the uncached algorithm for shared DAGs,
mutually recursive components, different component entry orders and composed
unanchored wrappers. Additional cases cover bucket collisions, cache exhaustion,
300 distinct anchored types, and cached or precomposed subtrees crossing the
256-edge limit. Mixed encoded/native records and recursive native children
exercise distinct descriptor domains. The final Store library run passed all 93 tests, including these regressions and
module-wrapper composition. Its log is
`rrt/tmp/graph-candidate/store-domain-tests.log`. The actual Fourcans six-test native build also passed in 4m37s after the final
composition/domain fixes. Its large concrete root still emits allowed
const-evaluation warnings; the earlier foreign `ModuleRef` entry-point error is
resolved. The first traversal-only candidate did not pass that application
compile. The later canonical build exposed the separate generic decode boundary
described below; a native test pass does not establish that artifact build.

The native trait default leaf and array descriptors still use ordinary type
anchors in the first guarded artifact of this fix. Their current encoded
counterparts are unanchored, so they do not reproduce the dual-derived record
collision. A four-line consistency follow-up is staged outside production during
artifact qualification; custom descriptor authors must keep different
representation domains distinct.


## Remaining foreign generic decode boundary

The subsequent canonical Fourcans descriptor build instantiates
`Memory<parallel::Progress, parallel::Error>::decode` through
`Versioned<R>::decode`. Its derived encoded header uses `Self::SCHEMA`, which
computes the complete generic value contract. This still crosses rustc's foreign
generic const-evaluation lint threshold even though the six native application
tests pass. The token example independently reproduces it. The benchmark crate
uses an explicit, documented local allowance while this SDK issue is investigated;
no graph bounds, digest inputs or runtime checks are relaxed.

An unapplied experiment in `rrt/tmp/graph-composition/` structurally proves an
acyclic composition boundary before referencing independently compiled child
contracts. Recursive graphs retain the full algorithm. Fifteen standalone
contract/graph tests pass, including independent closed recursive children. A cross-crate 512-leaf generic stress fails the default
lint with the original whole-graph expression; the composition proof compiles
with default lint and produces the identical digest. Single-run compilation
was 23.99 seconds versus 22.17 seconds for an explicitly allowed original
reference, so this currently establishes a valid evaluation boundary, not a
total compile-time speedup. Actual SDK integration is still required through
native slots and collection wrappers; moving the work only one wrapper deeper
is insufficient. This experiment is separate from the guarded runtime baseline.
