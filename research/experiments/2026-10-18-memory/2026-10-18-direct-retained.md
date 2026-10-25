# Direct retained collections: selected design

The implementation separates collection representations while retaining one
Store, one actor root and the existing opaque module and upgrade model. A memory
contract can contain `retained::Map<Id, Entity>` beside
`stable::Map<EventId, Event>`. The [authoring guide](../../../ver1/docs/retained.md)
describes the API; the [IC review](2026-10-18-retained-native-ic.md) records the
independent safety and target review.

## What changed

The encoded retained path already borrowed bytes without a backing copy, but
still used encoded collection layouts and value codecs. The new Map, HashMap and
Vec have private native layouts. Their admitted inner loops use direct loads
and stores, with no Store call or value codec per element. Map uses a B-tree;
HashMap uses open addressing and backward-shift deletion; Vec uses dense indexed
segments. The benchmark supplies both ordinary Rust collections and the same
native algorithms on runtime-heap buffers.

`Retained` is a separate compile-time value contract, not a `Codec` extension.
Fixed scalars, arrays and derived `repr(C)` records carry their exact native ABI.
The derive writes fields individually so Rust padding is not copied into
initialized byte storage. Values are reference-free and all their non-padding
bit patterns are valid. Dynamic text and owning module handles remain supported
by the encoded collection family; that family has not been retained merely for
compatibility with an older prototype.

The shared allocator's allocation limit led to segmented payloads. Changing its
format or allocating one contiguous multi-megabyte buffer was unnecessary.
Private directories let a collection select a segment directly. Admission checks
the live owner and root allocation; selected ranges are bounded before unsafe
access. It does not traverse every allocation or revalidate every element.
Segments remain ordinary Store-owned blocks, reclaimed by existing retirement.
No native tracing collector, local journal or separate persistent root was added.

Unchanged handles survive KEEP and are adopted by root conversion. Native ABI
changes are reflected in the recursive root contract. Ordered native Map value
conversion uses the existing continuation engine and batches source reads and
target writes. This adapter preserves aliases, but does not consume source
segments before cutover. HashMap and Vec changed-element convenience adapters
remain future work. The stable facade supplies typed Map/HashMap conversion
helpers over the existing encoded adapters.

## Qualification and comparison

The fresh native run passed 799 test executions in 114 suites, with one ignored
example; the subsequent stable conversion test passed four placement/budget
scenarios. Authoring, codec-contract and SDK static checks passed. Coverage
includes 100,000 entries, segmented growth, model comparisons, malformed selected
addresses, scoped borrow escape rejection, padding, aliases and bounded reopen
during conversion. These are scoped qualification counts, not a rerun of every
historical SDK test or performance campaign.

The [PocketIC campaign](../../archive/docs/bench/retained-native/README.md) records actual wasm64
artifacts, source inventories, lifecycle checks and instruction/memory results.
The selected full-run archive is
[`2026-10-18-093804`](../../archive/benchmarks/retained-results/2026-10-18-093804).
The [selected report](../2026-10-18-retained-map-access/benchmark-2026-10-18.md) records
four fresh Wasms, all 45 cohorts / 1,215 samples and the successful lifecycle
gates. All 289 input fingerprints matched before build, after build and after
execution; the independent IC reviewer verified the artifacts and receipts.
Earlier preflight/fixture failures are preserved separately: a source-change
guard rejected the initial build; the first cleanup assertion overlooked
descendants queued at scope finalization; a growth input inferred Candid
`vec int32` instead of the endpoint's `vec nat64`. Neither fixture failure was a
native collection defect. Their correction was followed by actual IC lifecycle
qualification, rather than removing the checks.

The comparison distinguishes complete measured body intervals from admitted
inner loops. A warm loop can approach its matching heap algorithm while a
single public operation still pays for root access, resource admission and IC
tracking. The runtime may have touched a small heap buffer's tracking region
before the body counter begins. No explicit warmup in a restored message does
not mean every comparison buffer begins with an untouched tracking region.
Standard Rust collections also differ in algorithm, layout and hashing. The
same-core controls share lookup algorithms but differ in some growth/copy
policies and physical placement.

## Further opportunities identified by review

These are candidates, not selected optimizations or measured savings:

- Combine repeated native admission and no-growth writer preparation within one
  borrow. Keep actual liveness and selected range checks.
- Reuse the selected segment proof across iteration/probing until a segment
  boundary, if generated code has not already removed repeated work.
- Avoid rewriting an ordered Map header on an existing-value-only change.
- Native payload revisions currently have no SDK semantic readers. Omitting
  their publication requires changing the unsafe author capability's contract;
  ordinary objects and revision-dependent encoded cursors must remain versioned.
- Improve segment packing against buddy allocation. Current u64 Vec segments
  round 131,072 payload bytes plus an allocation header to 262,144 reserved bytes;
  u64/u64 HashMap segments reserve 262,144 bytes for 196,608 payload bytes. This
  is geometry/rounding overhead, not leaked resources. Compare any denser layout
  against its extra indexing work and measured IC placement costs.
