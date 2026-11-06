# Fresh slab lifetime: batch 10

Qualified factory `3ac3658cff66d6eae6a1b02df6ef429bb0191b6a`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. Root independently reviewed and
reconsumed the original artifacts before this notes-only closure. No product
implementation, verifier or trusted initializer changed.

The [runner](../../tools/slab_lifetime.py) compiles the exact production Slab
initializer, allocation suffix, link/unlink methods and complete small-release
branch. A real exclusive, aligned 256-byte `MaybeUninit` owner has no typed Slab
initially. The checked caller establishes the empty partial-head branch premise,
constructs the actual 32-byte header including its nine reserved zero bytes,
issues the first one-byte class-0 allocation, writes it and releases the last
live allocation. Production geometry stays unchanged: stride 8, capacity 28.
Ordinary and all three hinted domains are checked, native64 little-endian.

This is a selected-fragment contract, not full allocation or arbitrary histories.
The supplied `SpanHeap` carries the actual exclusive mutable span owner. Its
explicit checked local `release_span` validates the exact pointer/order and
moves that non-Copy owner into a return slot; completion rejoins the same storage.
The formal result does **not** establish the SDK buddy/provider handoff. A
consuming `Live` ticket borrows the owner, preventing parent access or duplicate
release. The compiler control rejects a second release with exactly E0382.

Each formal execution initializes and frames a queried byte in [33,256), plus
queried bytes in two independent physical resources; the remaining unused
payload may be uninitialized. These universal byte queries cover every untouched
payload position, including seven padding bytes of the issued cell. All partial
heads and page bins start null; exhaustive symbolic queries check they remain
null after release. These are explicit fresh-state and queried-byte populations,
not an arbitrary populated heap or simultaneous arbitrary-byte image theorem.
Header initialization, no out-of-bounds/uninitialized access, allocation bytes,
list removal, single resource return and same-origin rejoin are checked together.
Normal pointer, overflow and unwinding checks remain enabled, unwind 40 and the
ordinary 90-second cap. Standard/compiler/Kani native memory semantics remain
trusted; no Wasm or universal Rust provenance theorem is claimed.

A separate [native witness](../../proofs/slab-lifetime/native.rs) compiles the
complete unchanged production allocator. A supplied non-Copy 64-KiB aligned page
resource implements PageSource, owns its storage throughout, and admits exactly
one allocation and one matching return. Twelve cases cover ordinary/all hinted
domains and three byte patterns. They execute actual acquire/split, header
initialization, allocation, last release/coalescing and provider return, then
check every framed byte in [768,65536). This is finite execution evidence for
that supplied provider, not a formal built-in PageSource or arbitrary-history
proof.

## Reviewed qualification

All original outputs below lived under the lane's ignored `verification/tmp/`.
The final driver exited 0; root reconstructed every stage and source mutation,
checked all 25 input bindings, pinned tools/compiler and all sealed artifacts,
and independently readmitted the original reports and inventories. No verifier
or witness was re-executed by that audit.

| Component | Original output suffix | Result |
| --- | --- | --- |
| Ordinary/hinted positives | `20261106T180313Z-positive-8ea7dc25` | Both pass; 31 authored assertions each, one/three reachable covers |
| Origin control | `20261106T180416Z-wrong-origin-2a3551d0` | Only designated false assertion fails |
| Neighbor control | `20261106T180507Z-neighbor-c4bf85c8` | Only designated false assertion fails |
| Duplicate-return control | `20261106T180559Z-duplicate-return-b751e065` | Only designated false assertion fails |
| Header body control | `20261106T180653Z-header-body-28096750` | Actual child exit 1, exact source-correspondence refusal |
| Allocation body control | `20261106T180653Z-allocation-body-af708c01` | Same exact refusal |
| Release body control | `20261106T180654Z-release-body-3f155289` | Same exact refusal |
| Moved-ticket control | `20261106T180654Z-double-release-3eb7cc3c` | Compile exit 1, only E0382 |
| Full-source native | `20261106T180655Z-native-aa80c7b1` | Compile/run 0/0, exact sentinel |

Each semantic control retains all 31 true support assertions and a reachable
lifecycle cover. The independent [manifest](../../tools/slab_lifetime.toml)
pins every authored assertion/cover in the reachable call closure. All nine
focused admission tests pass, including exhaustive byte/table query population.

The initial full-allocator Kani attempt reached its unchanged 90-second cap and
remains unqualified. Earlier fragment cohorts preceded explicit empty-head and
full untouched-byte framing; the superseded driver exited 143 after its child
completed. They are not substituted for the final cohort above. Jobs ended and
the lane lease was released. Evidence remains ignored until root cleanup; these
historical identities do not require permanent retention of generated output.
The confirmed runtime-fix counter remains **2**.

```sh
RUSTUP_AUTO_INSTALL=0 python3 -B verification/tools/slab_lifetime.py all
PYTHONPATH=verification/tools python3 -B -m unittest test_slab_lifetime
```
