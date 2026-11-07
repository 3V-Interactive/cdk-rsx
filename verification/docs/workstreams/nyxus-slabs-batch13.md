# Nyxus populated slab hooks and owning slot reuse, batch 13

Baseline factory `a2f73e0b`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. No SDK or runtime implementation
changes. Runtime-fix counter remains **2**. The reviewed original identities
below retain their declared local and selected-path scopes.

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

## Reviewed original cohort

Qualified producer `02dad968eaff784a7c480ebf949f7d161666996d`, SDK unchanged
at the pin above. Root independently reconsumed all twelve original artifacts:
source/selector reconstruction, complete independently declared obligations,
stage/tool/profile/environment/command/exit records and all native compiler,
binary and designated move-rejection identities. A second read-only reviewer
checked source, slot geometry, initialization and ownership premises with no
blocker. This review performed no proof or native re-execution.

| Original suite | Outcome | Seal SHA-256 |
| --- | --- | --- |
| `134929Z-source-control-ae9f8cdc` | Resealed source head-publication mutation rejected | `5d7e2642e1a1df3e3c93eeffcab349e94de7027f74d15921e633102213f73a93` |
| `134929Z-native-32eec1dd` | 1,848 header cases and 288 public owning comparisons pass | `620689b30c9878bb7d0c934af72131859596ee20595bfdb786680c137d11222a` |
| `134930Z-move-fd331bc0` | Exact duplicate consuming-release E0382 rejection | `2f309961bbf073d69412c3f011dcec0e395efb5c39017046a017c405ad1b7db2` |
| `134934Z-link-heap-affb46f4` | Ordinary all-class prepend passes | `7c5deca3c71f6da0f9f0311174ee501503b95a074c7e76c54999d46d40db358c` |
| `134944Z-link-hinted-683ad0b8` | All hinted domains/classes prepend pass | `b3de5ba3044c461240486b0c358388755eda1b3c81b41f0240686c6aae557451` |
| `135021Z-unlink-heap-ae52d743` | Ordinary singleton/head/middle/tail removal passes | `9d5532cade67457381cb2af22d2eaa832b7d90ae0ddefda1f7bbee31e8cdacb1` |
| `135034Z-unlink-hinted-48b52639` | Hinted domains/classes removal passes | `61f387305da82c3642015ced51f890fdc3ccc9eb38a2df7eec9499507d7f084d` |
| `135111Z-head-negative-fe899b08` | Only false head-retention assertion fails | `3064fd83b1252434682f7a683cbc0d927ca8f78a392d380dbfb9d4fe7423fc5e` |
| `135120Z-middle-negative-c37cf569` | Only false middle-edge assertion fails | `4703dc67658c3cb3461bff4d59a27fc962af9d9f012465ed7f3ab40582ceb70a` |
| `135130Z-owned-heap-7642d2cf` | Ordinary owning source cuts pass | `3ee1f48cc55b189597277cc7f722cc5397f66965c6e569fc2cf1895302deba85` |
| `135158Z-owned-hinted-bfed5e3b` | Hinted owning source cuts pass | `8f56b7a49767ff1cda8f09e6d4754b8749a9efb4f56569e4a041b280a1c2b9a4` |
| `135236Z-owned-negative-30245ff1` | Only false partial-head assertion fails | `48fc01d4334b44c11ce8c16280eb74a84377c54dfb8b4ce4cc6f5af84fab05c5` |

Original directories have prefix `verification/tmp/nyxus-slabs-20261107T`
under `playground/verification-20261107-13/g-nyxus/`. Original map log
`verification/tmp/nyxus-slabs-final-all-02dad968e.log` has SHA-256
`397c11b23b524a132227bb13c72d07318c48ca68dc2e4c912222a709ebec749b`.
Six positives have 90 source-authored assertion instances and 17 reached covers.
All three false claims fail exactly their designated assertion; mandatory
support assertions remain reachable. The final owning negative uses a symbolic
query after a fixed query correctly failed reachability admission. Sixty-two
focused/shared tests passed. Supplied initial full census, complete public
formal dispatch, provider/final-page authority and Rust alias/Wasm boundaries
remain open. Generated output is removed after this authored closure.
