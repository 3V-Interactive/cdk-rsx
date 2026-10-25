# Minima foundation, 2026-10-21

Base: c2e3b59ef24e4b793353635820b1d734eace31bf. Foundation commits:
`a1661f57` (API/storage/crate skeletons), `32f6c69a` (native tests and final
ownership/span checks). Worktree: `worktrees/foundation`; this evidence is outside
the disposable worktree. No complete SDK or canister Wasm build was run here.

Implemented boundaries:

- `cdk-rsx-engine-minima` owns fixed encoding, root/owner/block authority and
  explicit workspace. `cdk-rsx-collections-minima` is a separate algorithm crate.
- The sole physical `Memory` is owned by one transient provider. A retained
  Nyxus `Root` owns compact allocator metadata. Move-only `Collection`/`Block`
  descriptors hold exclusive physical payload blocks and cannot be decoded or
  cloned into owning edges. Only nonowning collection identities are fixed-codec.
- Every physical payload block is an absolute 64 KiB run. Node fetches are 4 KiB
  aligned within that run. Physical block zero holds an isolated format marker;
  no allocator bytes share payload blocks.
- Collection Drop uses retained authority only. It returns whole blocks and
  retires its owner. Reuse changes generation and zeroes previous bytes; maximum
  generation slots are never reused. Empty collections claim no payload block.
- `Arena::hylix_memory` creates a single leased virtual contiguous `Memory`
  backed by disjoint physical pages from the same authority. It leaves Hylix,
  Nyxus, Store and platform runtime implementations unchanged. Independently
  acquiring another stable allocator is forbidden. Provider attachment and
  Hylix-image leases prevent duplicate safe writers. Teardown must release both
  transient providers before KEEP.
- Full and narrow fetches check owner/generation/bounds in retained memory, then
  read the requested stable bytes directly. There is no stable metadata fetch,
  automatic cache or retained Rc clone on nonempty read/write spans. No-fetch
  validation uses `Storage::same_root`; wrappers should forward that method.
- `Fixed` encodes source-known exact widths and field offsets, with LE integers,
  exact bytes/UTF-8 bytes, arrays, tuples and concrete records. No native padding,
  pointers, tags or per-entry lengths are serialized. Fixed key identity and
  comparison semantics are a separate explicit unsafe contract.

Qualification:

`cargo test --manifest-path ver1/Cargo.toml -p cdk-rsx-engine-minima --offline
--locked` passed seven native tests and one record doctest. The native counter
provider proves exact requested spans, including one 4 KiB node fetch into a
borrowed aligned buffer reused by two collections, one 32-byte fixed-slot fetch
with no other provider read, and the two spans needed across a physical block
boundary. Isolation, whole-block Drop/reuse, zeroing, foreign/stale identities,
exclusive provider/image leases and mutation-error abort were exercised. A real
Hylix Arena was formatted, grown, used alongside Minima allocations, closed and
reopened through its virtual shared provider with bytes preserved.

These counts establish native provider calls, not IC instruction counts or page
fees. Actual wasm64 Store/KEEP admission, teardown, upgrade rollback and measured
first-read behavior remain root integration gates. The root agent owns those
gates and full documentation checks. The implementation reviewer found no
remaining material native ownership/lease blocker after reviewing the final
source, but did not substitute that review for the actual SDK lifecycle gate.

`native-tests.txt`, `toolchain.txt`, locked dependency `metadata.json` and the
explicit foundation-source `SHA256SUMS` preserve this run. Existing warnings were
limited to redundant package homepage/documentation fields elsewhere.
