# Nyxus populated slab hooks and owning slot reuse, batch 13

Baseline factory `a2f73e0b`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. No SDK or runtime implementation
changes. Runtime-fix counter remains **2**. Final producer/artifact identities
follow independent integration review; assignments or preparations are not
substituted for qualified outcomes.

The [runner](../../tools/nyxus_slabs.py) compiles the complete unchanged original
SDK transient/allocation sources. The first component calls actual `link_slab`
and `unlink_slab` on four distinct real typed Slab owners. Class and framed-bin
queries cover all77 classes; ordinary domain0 and all three hinted domains have
separate actual Heap/HintedHeap callers. Exact construction covers empty and
populated prepend, singleton/head/middle/tail removal, reciprocal-link repair,
all untouched pointer links, all counters/domain and each queried reserved byte,
plus every queried exterior partial/page bin.

This is a bounded **local structural header theorem**. Payload metadata is
arbitrary and framed; it is not assumed to satisfy or claimed to establish a
global live/free/bump or whole-Heap invariant. The distinct header objects grant
actual native pointer validity for these calls. They supply neither allocator
page origin, arbitrary-list reachability/acyclicity nor Rust alias-model validity.
B7's conditional unlink and trusted link import do not establish this source-exact
actual raw link producer; B12's page-bin prepend is another operation.

The second [owning caller](../../proofs/nyxus-slabs/owned.rs) supplies a real
aligned256-byte span with its actual32-byte Slab header and224-byte MaybeUninit
payload. It starts from a supplied full class0 header (28 live, bump28, no free
cells). The sole payload owner splits safely into one eight-byte affine slot
and two live complements. Only the queried byte is initialized initially;
remaining bytes may be uninitialized and are not read. Releasing consumes its
non-Copy LiveCell; actual `span_base` is checked against this same header.

The checked source decrement proves the nonfinal branch guard. The exact
nonfinal release tail writes a terminating free word and calls actual populated
`link_slab`. The exact complete partial-allocation arm reissues that same slot,
restores full live/free/bump state and calls actual `unlink_slab`. The old tail
and its live neighbor survive. Every released slot index and queried payload
position is symbolic; complete byte/initialization effects rejoin the supplied
owner. A separate native compiler control rejects duplicate consuming release.
These private witness types enforce ordinary Rust affine moves; they are not a
new product API or a generic proof of all allocator-issued capabilities.

The first complete public release/allocate caller at `c1a3c6330` reached the
ordinary90-second Kani cap (about2M variables/10M clauses). No larger cap or
whole-Heap retry followed. The source-preserving smaller cut uses the existing
reviewed [release selector](../../tools/slab_release_fragment.py) and
[allocation selector](../../tools/slab_allocation_fragment.py); complete bodies,
exact fragment digests and original SDK prefix remain independently captured.
Layout/dispatch/acquisition and actual page-provider authority are excluded.
The full-header initial state is supplied, not derived from a complete issuance
history or counter census. Nothing infers sole-page ownership from `live == 1`.

All ordinary safety, pointer, initialization, overflow and unwind checks remain
enabled, unwind4 and90seconds per harness. Initial array `Arbitrary` fixture
construction exceeded that unchanged bound; explicit independent scalar seeds
removed only fixture loops. No source operation or check was suppressed.

Semantic negatives falsify old-head retention, middle-edge removal and the
owning full-to-partial head. A resealed altered original head publication must
fail canonical source admission. Source obligations are inventoried before
running; a failed/unreachable mandatory support assertion is not accepted.

The native complement uses the existing pinned production compiler and original
SDK source:1,848 local header cases plus288 owning comparisons across ordinary/
all hinted domains, boundary/interior slots and initialized-byte queries.
Its owning path executes complete public release/allocate, separately from the
formal selected-path theorem. Native success does not close the capped formal
public entry or establish PageSource/physical-world/IC rollback semantics.

Reproduce with `python3 -B verification/tools/nyxus_slabs.py all`; consume an
original using `audit --output ... --seal-sha256 ...`. All generated output stays
ignored until integration review and cleanup. Source, tools, complete stage,
commands/environments, real process exits and semantic results remain separate.
No production bookkeeping, rollback journal, migration messages, compatibility
adapter, provider scan or instruction/Wasm change is introduced.
