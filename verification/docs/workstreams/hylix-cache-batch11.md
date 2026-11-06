# Hylix decoded-cache coherence — batch 11

This lane starts at factory `c95e4ec5`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. It advances the actual Arena
descriptor/header caches, distinct from the WorkingSet dirty-byte components.
The SDK implementation is unchanged. Qualification identities and results will
be recorded only after a frozen run and independent integration review.

## Source contract

The [runner](../../tools/hylix_cache.py) selects complete unchanged actual
Block, Arena, Header, Slab and Allocator declarations, the production constants,
the complete Slab implementation, and twelve Arena cache/publication/discard
methods. It reconstructs every selected byte before admission. Methods retain
their original bodies; frame_discard's trait method is projected into the
selected inherent implementation. Unused imports and unrelated Arena methods
are omitted. Neither cache array, slot computation, field nor conditional is
replaced. No proof annotation or runtime bookkeeping enters product code.

Eight positive Kani harnesses check:

- Full symbolic Slab encode/decode round trip, covering every persisted field.
- Exact misses and a real immutable collision with a pending dirty descriptor;
  a subsequent mutable collision writes the old descriptor before replacement,
  then actual publish_slabs completes the replacement. Another actual cache
  slot and its descriptor remain unchanged; exact write origin/order is checked.
- Unscoped immediate save and exact clean-hit exclusion of I/O, separately from
  invalid descriptor-address rejection before reading, including overflow.
- Exact header identity including offset/generation, collision-preserving
  invalidation, offset reuse with a different generation, exact sixteen-byte
  publication and a preserved neighbor cache entry.
- Populated decoded-cache discard without any byte publication.

Three independent false semantic claims concern slot-only identity, stale
retired headers and lost dirty-victim publication. They retain reachable true
assertions/covers and must fail only at their exact source assertion. A separately
resealed body mutation drops the allocation offset from cached_header's exact
comparison and must fail canonical source admission. That body rejection is
not a semantic proof of the changed program.

## Explicit lower seam and limits

The selected Arena retains both actual sixteen-entry cache arrays and uses one
exclusive initialized 8-KiB Box byte owner. The separately authored provider
executes checked-range reads/writes against that same owner, with explicit
active/writable/discard behavior. It is **not the actual WorkingSet**. The
cache result is conditional on that backing/frame contract. It does not prove
the WorkingSet HashMap, dirty buffers, allocator initialization, descriptor
allocation validity, whole-engine histories or physical IC authority.

Descriptors use fixed colliding addresses 4096/5120 and independent slot 4160.
The collision callers expand independent u64 seeds into descriptor payloads,
then force the named changed fields; this is not an independently arbitrary
Slab-field population. Only the codec caller quantifies all12 fields independently.
They are opaque cache payloads rather than a proof that every chosen Slab is a
valid complete allocator state. Header state callers use slot1/neighbor5, fixing16 hash-input bits and leaving
48 generation bits symbolic, including bit63. A separate actual hash-geometry
caller checks all u64 words; it does not lift the bounded state callers. Length
fields retain explicit codec-width bounds.
Cache insertion has a supplied canonical-admission premise; deallocate's full
allocator transition remains outside the formal scope. Tests preserve native64,
normal pointer/memory/overflow/unwind checks and the ordinary 90-second caps.
Rust/compiler/verifier/stdlib behavior and Memory's ownership law remain explicit
trust boundaries. No arbitrary-history, byte-frame lifting or Wasm/IC theorem
is inferred.

The separate native complement builds the complete actual SDK Hylix unit-test
binary with the pinned production compiler and runs eight named cache tests
individually. It covers full decoded caches, real WorkingSet, allocation/reuse,
read-only abort, discard and test-host restoration after partial publication.
Native snapshot restoration is neither IC rollback nor a formal extension.
The runner captures SDK/dependency/compiler/environment/binary identities,
actual exits, exact nonempty test populations and all prior output hashes.

## Reproduction and admission

Use the preprovisioned immutable tools and private worktree caches:

```sh
RUSTUP_AUTO_INSTALL=0 python3 -B verification/tools/hylix_cache.py all
PYTHONPATH=verification/tools python3 -B -m unittest test_hylix_cache
python3 -B verification/tools/hylix_cache.py audit --output /absolute/original/run --seal-sha256 ORIGINAL_SHA256
```

The authored TOML inventory independently pins every proof/support file and
every assertion/cover selector before execution. The runner seals clean source,
canonical stages, tools, commands, actual child exits and reports, and rechecks
all original inputs after execution. Integration consumes the original seal
before notes-only closure. Generated translations, receipts, raw reports,
compiled tests and logs remain ignored; only useful authored source and this
scope note belong in Git. The runtime-fix counter remains **2**.

Initial preparation at `22139dad` built the complete SDK unit-test binary but
refused its location before running any case: the runner expected ordinary
Cargo's deps directory instead of the pinned content-Cargo per-package build
layout. Admission now requires that exact package/hash/out layout and the
Hylix manifest/source identity. This was a harness repair; that stopped attempt
is not a native or formal qualification cohort.

At `8e641eca`, the first declared test filter selected zero tests because the
SDK module is allocator_tests. The nonempty-population check correctly refused
it. The repaired prefix names that actual module; no zero-test run contributes
evidence. Both repairs leave the proof algorithms and SDK unchanged.

At `9767baf8`, native, codec and descriptor collision passed, then the combined
raw-save/arbitrary-u64 invalid-address caller reached the ordinary 90-second
cap. It supplies no arbitrary-address theorem. The next source separates that
address-only caller with an empty cache from raw save/hit; the actual cache
methods, caps and safety checks remain unchanged. Integration also requested
canonical command and fixed environment-key/value reconsumption, including
exact native Cargo commands. Synthetic resealed command/settings drift must
fail that independent admission gate.

The separated empty-cache arbitrary-address caller at `99d764a7` also capped
90 seconds. Its literal error-string pattern introduced memcmp obligations;
the next diagnostic checks the corruption variant and exact zero-I/O guarantee
without requiring error-text equality. This does not alter the selected
production method or claim a result from either capped run.

At `8d92fbe6`, the separated arbitrary-u64 refusal theorem passes with all safety
checks and the complete selected cache method. The fresh driver then passed
native, codec, descriptor collision, raw save and refusal before the combined
header metadata/publication caller reached its ordinary90-second cap. The next
source separates metadata transitions from byte publication/reuse while keeping
full-width symbolic generations and the unchanged selected methods. No result
from the capped combined caller is exported.

The separated metadata caller at `9cc4f578` also capped90 seconds with an
unconstrained dynamic cache index. The next pilot keeps an arbitrary original
u64 generation and branches on actual slot==1 before constructing the owning
fixture. This is a declared slot-one case, not a full cache-history theorem.
A separate actual hash-geometry caller ranges over all u64 words; it does not
automatically lift a bounded cache caller.

The actual-slot guard pilot at `4c1544e2` also capped90 seconds. The bounded
constructor fallback fixes the actual hash-input bits for slot1 (neighbor5),
with48 unconstrained generation bits. These source-named slot-one callers are
not an all-key-domain cache theorem; the separately checked all-word hash
geometry supplies no implicit symmetry or representation bridge.
