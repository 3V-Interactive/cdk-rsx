# Hylix decoded-cache coherence — batch 11

This lane starts at factory `c95e4ec5`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. It advances the actual Arena
descriptor/header caches, distinct from the WorkingSet dirty-byte components.
The SDK implementation is unchanged. Qualification source is factory
`c8a81a21e563006d736c81e0ec9864e6ca94b49d`. Root independently reconsumed all
thirteen original artifacts before this notes-only closure. Later documentation
or merges do not relabel that source or extend the stated bounds.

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

## Independently reviewed qualification

The original complete driver exited0 at the frozen source above. All eight
positive harnesses pass38 independently inventoried authored assertions and eight
reachable covers, with every emitted ordinary safety/unwind result retained.
Each of three negatives exits1 with exactly its designated authored failure and
no additional failure; its true assertion and cover remain reachable. The
canonical body mutation is refused after resealing. The complete-SDK native
metadata/build and all eight exact named cases exit0.

Root's separate read-only audit reconstructed canonical stages and command/
fixed-environment declarations, reauthenticated tools, reread complete source
obligations and actual exits, and consumed all original seals. Native review
also checked compiler/Cargo/environment/dependency closure, exact test populations
and the sealed test binary. It ran no new solver, compiler or test binary.

Original map: `verification/tmp/hylix-cache-reviewed-cohort.log`, SHA256
`fbc4910b155a4cb71f05b1bb0cf51663644a4acf6f6fc91a67dd13502de57597`.
All output basenames below are relative to the original B worktree's
`verification/tmp/`. Their identities remain historical after evidence cleanup.

| Original output basename | Original seal SHA256 |
| --- | --- |
| `hylix-cache-20261106T221401Z-native-f9d22a85` | `af187ebb105db94dfeee9f0aba7770b6b4b5a57464d96e5295423a30760e8818` |
| `hylix-cache-20261106T221417Z-body-control-89e8b937` | `bcf90b25254c4a6099c713a11efab1d6cfe485a4211b0a522b02f530b1841589` |
| `hylix-cache-20261106T221420Z-slab_codec_round_trip-db82f141` | `e8062de57a118d36e2ee873f526848518fa0981b33cfca4eb22135dc96e89663` |
| `hylix-cache-20261106T221432Z-descriptor_collision_preserves_pending_and_publishes_before_reuse-9e6a31d2` | `7057b8f57bed98a66355c768a71a479c9987df43e270fa582cd589ca603b00e0` |
| `hylix-cache-20261106T221535Z-unscoped_save_hits_clean_cache-ba07c54c` | `9a47bc173d5c70211d11664e466685ed95febd9d2b1c43fe781f5e8c43ef5076` |
| `hylix-cache-20261106T221554Z-invalid_descriptor_reads_reject_before_io-1f0d4db3` | `b440255ab43f0050fdc194c8f32bbed2d6cd836847fc8ca9765cace5ae9308dc` |
| `hylix-cache-20261106T221614Z-header_slot_one_exact_keys_and_invalidation-14f445b6` | `3a6e97d161909ff115fa4b342f5763f654d70033c356a47a03532177ec87b130` |
| `hylix-cache-20261106T221647Z-header_slot_one_publication_and_generation_reuse-999c5a44` | `289bcffea6488bd69e423b095421f7162e674b3dbceb09c3a3f34e5d42659423` |
| `hylix-cache-20261106T221710Z-header_hash_geometry_for_all_words-502fbf67` | `7510980382df95710eb6d451807b7f21bd067edb41adc55cf574723709fceb24` |
| `hylix-cache-20261106T221717Z-discard_clears_pending_caches_without_publication-30f38d8d` | `41827a9c456ccac65d58dece2df3491747fca5d68a7358a0a0ba402c97141e24` |
| `hylix-cache-20261106T221803Z-key-negative-96defbb0` | `edc23aa2d51d134dad8c404afe6fe8bfd9f3b1343eafb0fb1bd5da0537648882` |
| `hylix-cache-20261106T221817Z-invalidation-negative-8c56f0ee` | `18c74a92bb2494f7749129c164d899a6648ed59964e50c6806eeeff7c304d828` |
| `hylix-cache-20261106T221837Z-eviction-negative-72ee751b` | `e0a65b70ad3d074946b619353cb30005f6ebc287cafc696dc49cceeec44b7656` |

| Positive component | Total emitted checks, including covers | Authored assertions / covers | Verifier seconds |
| --- | ---: | ---: | ---: |
| Slab codec |166|1 /1|2.63|
| Descriptor collision/publication |818|11 /1|51.93|
| Unscoped save/clean hit |758|2 /1|7.98|
| Full-u64 invalid-address refusal |392|2 /1|11.57|
| Bounded header exact keys/invalidation |305|8 /1|23.74|
| Bounded header publication/reuse |609|5 /1|13.85|
| Full-u64 hash geometry |13|4 /1|0.09|
| Populated-cache discard |957|5 /1|35.17|

These are component checks and host verifier times, not application coverage
percentages or IC instruction/performance measurements. All per-harness caps
remain90 seconds. The wide/combined header histories and literal-string refusal
attempts above remain unqualified. Only the explicitly bounded header callers
are exported; hash geometry does not supply their missing all-slot lifting.

All17 focused admission tests, documentation links, research index and whitespace
checks pass. The worktree/SDK are clean after this notes commit; owned worker
jobs have ended and the component lease is free. Original artifacts and the
worktree remain for integration-owner cleanup. No SDK implementation changed,
no new runtime defect was confirmed, and the running fix counter stays2.
