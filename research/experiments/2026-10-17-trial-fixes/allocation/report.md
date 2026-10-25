# Header-aware Object allocation implemented

`Object::new` and growing `Object::replace` now reserve initialized headroom within the **smallest physical buddy class** that can hold the actual encoded value, capped at `T::OBJECT_MAX_SIZE`. They use Store's existing fallible `allocation_capacity` helper, which includes the 64-byte header and enforces `MAX_ALLOCATION`. The previous payload power-of-two rounding is removed.

Changed production file: [object.rs](/srv/shared/code/icrustmem/ver1/crates/cdk-rsx-store/src/object.rs). New regression file: [object_capacity.rs](/srv/shared/code/icrustmem/ver1/crates/cdk-rsx-store/tests/object_capacity.rs). No record ABI, reference graph, memory version, migration, runtime validation pass, public compatibility alias, application or generic upgrade Engine/Job change was added. Root owns canonical documentation.

Existing reuse is still bounded by the saved `block_len`, which is the requested **initialized** extent. A physical class ceiling never grants access to an existing block's uninitialized slack. Encoded `meta.len` remains exact; publication, retaining new references before releasing old references, alias identity and old-block reclamation follow the existing paths. Fixed objects remain capped at their exact representation size. Empty values skip allocation. Helper capacity errors flow through the existing mutation-abort boundary.

Full class reserve was chosen over capping the previous power-of-two target: it guarantees one allocation per physical class as a value grows. The narrower alternative can relocate inside the same class, for example a type with maximum 1,036 bytes growing 961→1,025 bytes. Full reserve can initialize more slack initially, so this is a space/amortization choice, **not an assumed CPU optimization**. Cleanup and IC peers reviewed this choice and the initialized-boundary invariants.

## Actual native capacity results

Matched runs use copied **probe source**, not copied SDK source. Both builds use the production SDK, pinned compiler/caches, host target and shared build lock. `native-baseline.json` was captured before editing Object policy; `native-fixed.json` uses the implementation. The four runs reproduce exact trial Issue and private Document layouts at 256 and 2,048 rows. Documents keep their exact stable Blob identities and content through three conversions; two maps alias every document. These are native kernel controls, not 100k app or IC performance measurements.

| 2,048-row boundary | Baseline bytes | Fixed bytes | Change |
| --- | ---: | ---: | ---: |
| Tracker first conversion: allocated after drain | 5,498,880 | 4,135,424 | −1,363,456 |
| Tracker retained high water | 13,910,528 | 11,813,376 | −2,097,152 |
| Documents first conversion: allocated after drain | 18,107,648 | 16,010,496 | −2,097,152 |
| Documents first conversion: stable high water | 20,201,984 | 18,104,832 | −2,097,152 |
| Documents later-conversion stable high water | 22,299,136 | 18,104,832 | −4,194,304 |

At 256 rows, allocated savings are 171,008 bytes for tracker and 262,144 bytes for Documents; arena high water is unchanged at that size because allocation is in whole 1 MiB arenas. Descriptor-page counts are unchanged by this fix. All 56 census snapshots across each matched probe invocation account for every allocated block and free arena byte. Drained live counts match and retired counts are zero. Repeat conversions and later ordinary tracker allocations still reuse capacity.

The typical Document target is 772 encoded object bytes. Its reserved payload changes 1,024→960 bytes and its physical allocation changes 2,048→1,024 bytes. Source Documents remain in the 1,024-byte physical class; their initialized reserve increases 512→772 bytes under the source type's maximum. Tracker's short Issue allocations change 1,024→512 bytes and its long Issue allocations 4,096→2,048 bytes. Exact profiles and all repeated-conversion snapshots are retained in the JSON evidence.

The prior 100k application evidence is immutable. Roughly 102.4 MB less target allocation for similarly shaped 100,009 documents remains a projection until the application authors rerun the fixed SDK. Existing oversized live objects and backing high water do not shrink merely by opening a root or setting an equally sized value.

## Measured write/growth tradeoff

`native-probe/src/bin/write_profile.rs` wraps the public native Memory boundary and counts actual byte writes. It uses raw variable Object controls with maxima 1,036 and 4,096; it is not an isolated IC instruction benchmark. Its max 1,036 control keeps one live type while growing 508→772→961→1,025→1,036 bytes; it is distinct from the Document V1→V2 type conversion above.

| Both tiers, independently | Baseline | Fixed |
| --- | ---: | ---: |
| Max 1,036 sequence: Object payload bytes written | 4,569 | 4,829 |
| Max 1,036 sequence: allocations including initial | 3 | 2 |
| Max 4,096 sequence: Object payload bytes written | 11,711 | 14,050 |
| Max 4,096 sequence: allocations including initial | 6 | 5 |
| Max 4,096 sequence: final physical block | 8,192 | 4,096 |

The max 4,096 sequence is 100→129→193→449→508→772→961→1,025→1,985→4,000 bytes. It writes about 20% more payload bytes under full headroom. Total Store write bytes increase 14,507→16,401 retained and 14,936→16,988 stable in this control, despite fewer relocations. Conversely the max 1,036 total Store writes decrease slightly while payload writes grow 260 bytes. These are byte traffic counts, not instruction, dirty-page, RSS, latency or stable-API cost claims. `writes-{baseline,fixed}.json` preserves every sample.

## Focused regression checks

`test-object-focused.log`: **39 passed**: six new Object capacity tests plus existing Object access (8), layout (17) and preflight (8) checks. New coverage exercises both retained and stable placement:

- Payload boundaries 192/193, 448/449, 960/961, 1,984/1,985, powers of two and the type maximum, asserting actual physical classes and initialized payload extents.
- All incremental lengths 1..4,096: values, aliases and monotonic revisions stay valid; each physical class is allocated once; shrinking and reopen preserve the existing allocation.
- Type maximum 1,036: 961→1,025→1,036 fits one allocation. Fixed bounded slots and empty fixed/variable objects retain their semantics.
- Mixed variable records with duplicated descendant references: growth/edit, alias visibility, multiplicities, last-reference retirement and reopen.
- Maximum legal 1 MiB-minus-header payload, exact freed-allocation reuse with previously dirty bytes, zeroed new headroom and inaccessible bytes beyond declared extent.
- Oversized payload traps through the existing capacity error; the native host restores the complete image to model the IC rollback boundary.

The first test-authoring run contained an invalid exact-revision-count expectation; allocation metadata also advances revision. It was corrected to the meaningful public monotonicity/visibility assertion. The initial log is preserved separately; the focused final run passes. No production revision behavior was changed.

`compare.py` regenerates `comparison.json` and checks matched shapes, verification counts, drained resources and per-sample physical classes. The probe's immutable schemas remain owner-local; parents invoke child-owned upgrades through opaque handles.

## Remaining qualification and separate opportunity

The IC peer is preparing matched retained/stable Wasm controls for the allocation, growth, alias and rollback behavior after the root's shared-source freeze. Actual wasm64/PocketIC results will qualify instruction and initialization tradeoffs; no Wasm build was run by this lane before that freeze. The five applications remain paused until root resumes them on the fixed SDK.

Persistent Engine/Job bookkeeping remains a separate measured opportunity: alias nodes and ledger/ownership blocks round small records to 256-byte allocations, about 1.5 KiB per changed resource. A bounded concrete follow-up is packing fixed alias nodes and ledger records into resource-owned private slabs while retaining the generic continuation and alias-once semantics. Synchronous installation could eventually use a compact transient index, but the current 14 MiB allocator budget and shared-identity requirements need a separate design. Neither is part of this patch.

Reproduction commands are in `commands.txt`; source/artifact hashes are in `SHA256SUMS` and native executable hashes in `native-binaries.json`. Current Store/derive/Collections source inputs are recorded in `sdk-sources-at-native-fix.json`; other lanes were implementing their isolated API changes concurrently, so this source-input record is not a claim that those unrelated files were byte-identical at every baseline compilation. The baseline executable was not retained before the shared Cargo output was rebuilt; baseline Object source hash and complete probe/JSON evidence are retained. No production/app source beyond the assigned Object file was changed by this lane, and no commits or servers were created.
