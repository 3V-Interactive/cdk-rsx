# Populated upgrade capacity investigation

The large retained/stable increases are principally a **source-plus-target conversion high water**, including substantial persistent upgrade bookkeeping. They do not establish a leak. The final allocated-byte increases have much tighter explanations: tracker is almost entirely permanent descriptor-page high water; knowledge base adds that metadata plus a reproducible, avoidable Object allocation-class jump. The smallest useful SDK change is header-aware Object headroom. A separate synchronous installation conversion path could remove more staging overhead but needs broader correctness work.

Production SDK and playground files were read-only. All authored code/evidence is in this directory. No SDK patch, copied SDK, Wasm/app rerun, server, broad suite, commit or application algorithm change was made. These findings apply to SDK `976a31e317b35953af70900d293b7ef6d938d47f` and the recorded PocketIC 16 trials.

## Exact accounting from the existing app receipts

Numbers are bytes. [accounting.json](accounting.json) records the complete before/after counters, source JSON SHA-256 values and these derived quantities. [summarize.py](summarize.py) regenerates it from the frozen receipts and native output.

| Counter | Tracker before | Tracker after | Delta |
| --- | ---: | ---: | ---: |
| Retained exposed | 250,741,248 | 656,736,768 | 405,995,520 |
| Stable capacity | 92,078,080 | 92,078,080 | 0 |
| Allocated block bytes | 333,636,864 | 359,365,888 | 25,729,024 |
| Descriptor pages | 1,580 | 3,150 | 1,570 |
| Live resources | 101,101 | 101,101 | 0 |
| Retired resources | 0 | 0 | 0 |

Each descriptor page is `64 × 240 = 15,360` payload bytes, plus the allocator's 64-byte header, rounded to one 16,384-byte buddy block. Thus **1,570 new pages cost 25,722,880 bytes**, accounting for all but **6,144 bytes** of tracker allocated growth. This is permanent metadata capacity, with reusable descriptor slots; it is not priority payload growth. Source: [storage.rs:606](/srv/shared/code/icrustmem/ver1/crates/cdk-rsx-store/src/storage.rs:606), [descriptor_page:2729](/srv/shared/code/icrustmem/ver1/crates/cdk-rsx-store/src/storage.rs:2729), [create_resource:2767](/srv/shared/code/icrustmem/ver1/crates/cdk-rsx-store/src/storage.rs:2767). The existing whitepaper explicitly describes descriptor pages and owner/kind nodes remaining at high water: [kernel.md:444](/srv/shared/code/icrustmem/ver1/design/kernel.md:444).

The remaining 6,144 bytes are a small **net** of other allocation changes. The saved app reports lack a per-kind allocation census, so this investigation does not assign that residual to a particular map/control allocation.

| Counter | Knowledge base before | Knowledge base after | Delta |
| --- | ---: | ---: | ---: |
| Retained exposed | 150,290,944 | 422,003,200 | 271,712,256 |
| Stable capacity | 653,656,064 | 972,816,384 | 319,160,320 |
| Allocated block bytes | 793,687,296 | 921,365,504 | 127,678,208 |
| Descriptor pages | 3,184 | 4,789 | 1,605 |
| Live resources | 203,588 | 203,322 | −266 |
| Retired resources | 176 | 0 | −176 |

The extra descriptor pages cost **26,296,320 bytes**. The Document class jump below costs **1,024 bytes per typical converted document**, or **102,409,216 bytes for 100,009 documents**. Together that is 128,705,536 bytes, **1,027,328 bytes more** than the observed net allocated increase. This negative residual is consistent with the recorded cleanup of previously retired state and net resource reduction, plus rebuilt collection geometry. Exact separation of that residual needs an allocation census of the old app image; none was recorded. It is not evidence of extra copied Blob content. The existing app verified every one of the 100,009 exact Blob identities.

The boundary counters also support a precise free-space reconciliation without pretending to observe the upgrade peak. Each arena has 1 MiB of allocatable data. Inverting the saved retained geometry and checking the stable backing's 64 KiB rounding gives:

| Derived boundary quantity | Tracker before → after | Knowledge base before → after |
| --- | ---: | ---: |
| Retained arenas | 237 → 621 | 142 → 399 |
| Stable arenas | 87 → 87 | 618 → 920 |
| Allocatable arena bytes minus allocated block bytes | 6,101,760 → 383,025,920 | 3,230,464 → 461,706,240 |
| Band metadata plus backing rounding | 3,080,704 → 6,423,040 | 7,029,248 → 11,747,840 |

“Arena bytes minus allocated” includes group-owned free fragments. It excludes unused capacity *inside* allocated blocks and private-pool slabs. The receipts do not distinguish its exact global-free/group-free distribution or fragment classes. The capacity growth beyond allocated growth is therefore **376,924,160 extra unallocated arena bytes + 3,342,336 metadata/rounding bytes** for tracker, and **458,475,776 + 4,718,592 bytes** for knowledge base. Sources: [arena geometry:603](/srv/shared/code/icrustmem/ver1/crates/cdk-rsx-store/src/storage.rs:603), [arena_end:673](/srv/shared/code/icrustmem/ver1/crates/cdk-rsx-store/src/storage.rs:673), [stats:1279](/srv/shared/code/icrustmem/ver1/crates/cdk-rsx-store/src/storage.rs:1279).

## What conversion actually reconstructs

Tracker's Organizations converter rebuilds its organization map and each project map. Each Project owner upgrades its own module, rebuilds its issue map and converts every Cell to add `priority: 2`; label catalogs, accounts, permissions and activity handles are adopted. See [Organizations V2:37](/srv/shared/code/icrustmem/playground/issue_tracker/src/organizations/memory/v2.rs:37) and [Project V2:51](/srv/shared/code/icrustmem/playground/issue_tracker/src/project/memory/v2.rs:51). Issue object prefix grows **192 → 196 bytes**, including alignment. Representative 160/1,024-byte descriptions occupy **394 → 398** / **1,258 → 1,262** object bytes and retain their old physical classes under the current policy. Exact values differ with actual label/description lengths; the full app's final non-descriptor net increase is only 6 KiB.

Knowledge base composes Library → Folder → Document owners. Changed typed maps and module records are rebuilt. Each Document copies only its own fields, adopts `content` and `pending` handles, and initializes `summary: None`. Radix path maps and shared pin maps remain adopted. See [Library V2:38](/srv/shared/code/icrustmem/playground/knowledge_base/src/library/memory/v2.rs:38), [Folder V2:31](/srv/shared/code/icrustmem/playground/knowledge_base/src/folder/memory/v2.rs:31), [Document V2:51](/srv/shared/code/icrustmem/playground/knowledge_base/src/document/memory/v2.rs:51).

The SDK preserves placement and matching shared aliases, but creates fresh resource identities for changed Objects, modules and collections. The alias index ensures a Document referenced from both catalog and folder converts once. New records/maps retain their adopted descendants before the source graph is disposed. Old collections/records remain until cutover and cleanup. Source: [rebuild_collection:402](/srv/shared/code/icrustmem/ver1/crates/cdk-rsx-store/src/module/upgrade.rs:402), [upgrade_module:486](/srv/shared/code/icrustmem/ver1/crates/cdk-rsx-store/src/module/upgrade.rs:486), [convert_object:535](/srv/shared/code/icrustmem/ver1/crates/cdk-rsx-store/src/module/upgrade.rs:535), [alias reuse:571](/srv/shared/code/icrustmem/ver1/crates/cdk-rsx-store/src/module/upgrade.rs:571), [cleanup:1205](/srv/shared/code/icrustmem/ver1/crates/cdk-rsx-store/src/module/migration.rs:1205).

Every proposed change must keep this owner boundary: an owner converts only its own frozen state; parents compose child-owned upgrades through opaque handles. Neither a faster traversal nor an allocation fix requires parent/sibling/unrelated state reads.

## The avoidable Object class jump

The exact Document contract was reproduced in owner-private native probe memory files. Large content remains behind the same Blob, so its size does not alter Document record width.

| Document representation | V1 | V2 |
| --- | ---: | ---: |
| Canonical maximum | 822 | 1,087 |
| Object prefix | 504 | 768 |
| Object maximum | 772 | 1,036 |
| Typical object bytes, empty editors | 508 | 772 |
| Current reserved payload length | 512 | 1,024 |
| Physical buddy block including header | 1,024 | 2,048 |

The new optional bounded string has a **264-byte fixed object slot**, even when None: 4-byte option tag plus a 260-byte bounded-string slot. Its canonical None encoding is one byte. This padding follows the documented compiled object ABI and enables fixed field access. It is representation cost, not copied content. Sources: [Option object layout:616](/srv/shared/code/icrustmem/ver1/crates/cdk-rsx-store/src/codec.rs:616), [bounded string:847](/srv/shared/code/icrustmem/ver1/crates/cdk-rsx-store/src/codec.rs:847), [record_layout:80](/srv/shared/code/icrustmem/ver1/crates/cdk-rsx-store/src/codec/object.rs:80).

The avoidable part is `Object::capacity`: it rounds **payload length** to a power of two, caps it at the type maximum, then the allocator adds its header and rounds **again**. A V2 772-byte record requests 1,024 payload bytes; 1,024+64 crosses into a 2,048-byte block. The actual record needs only 772+64=836 bytes and fits a 1,024-byte block with 960 usable payload bytes. Store already has the exact header-aware helper used by collections: [object.rs:402](/srv/shared/code/icrustmem/ver1/crates/cdk-rsx-store/src/object.rs:402), [allocation_capacity:775](/srv/shared/code/icrustmem/ver1/crates/cdk-rsx-store/src/storage.rs:775).

At 100,009 representative documents, the fixed slot adds **26,402,376 encoded object bytes**. Current physical class growth is **102,409,216 bytes**. Header-aware headroom can remove the class increase for documents whose actual target representation fits 960 bytes. This is a source-derived prediction, **not a measured patched-SDK saving**. Exact native encoding cases for 0..8 full-width editors have target lengths `772 + 33 × editor_count`: 0..5 editors fit 960 bytes; 6..8 genuinely require 2,048-byte blocks. A None summary and a full 256-byte Some summary have the same object length. These cases are retained in each document run's `editor_encoding_and_class_cases`; proposed class fields are arithmetic, not allocations through a patched SDK. The existing app's recorded grants are sparse; no per-document allocation histogram was recorded for the 100k image.

## Controlled native evidence

[src/main.rs](src/main.rs), [src/tracker/memory](src/tracker/memory), [src/document/memory](src/document/memory) and [src/directory/memory](src/directory/memory) use public APIs against the unchanged SDK. These are focused kernel microprobes, not IC/app performance benchmarks. Tracker is one retained map of exact trial Issue Cells, 90% 160-byte / 10% 1,024-byte descriptions. Knowledge base is exact stable Document records + 1 KiB stable Blobs, with one retained catalog map and one stable folder map aliasing every document. It omits the full app's other owners/indexes. Constructors/converters remain owner-local.

The read-only FORMAT=9 census classifies every allocated block by tier, resource kind, flags, payload length and physical class; it walks the global free lists. Every snapshot asserts both `census allocated == public allocated_bytes` and `allocated + global free + group free == arenas × 1 MiB`. It changes no SDK checks or write behavior. [native-results.json](native-results.json) retains complete snapshots and [native-run.log](native-run.log) records the successful run.

| Shape/size | Boundary | Retained | Stable | Allocated | Descriptor pages |
| --- | --- | ---: | ---: | ---: | ---: |
| Tracker 256 | Seeded | 1,327,616 | 512 | 638,976 | 5 |
| | First conversion drained | 2,376,192 | 512 | 705,536 | 9 |
| | Second conversion drained | 2,376,192 | 512 | 705,536 | 9 |
| | Later ordinary population doubled | 2,376,192 | 512 | 1,260,544 | 9 |
| Tracker 2,048 | Seeded | 5,521,920 | 512 | 4,973,568 | 33 |
| | First conversion drained | 13,910,528 | 512 | 5,498,880 | 65 |
| | Second conversion drained | 13,910,528 | 512 | 5,498,880 | 65 |
| | Later ordinary population doubled | 13,910,528 | 512 | 9,942,016 | 65 |
| Documents 256 | Seeded | 1,327,616 | 2,376,192 | 1,952,000 | 9 |
| | First conversion drained | 2,376,192 | 3,424,768 | 2,280,704 | 13 |
| | Second / third conversions drained | 2,376,192 | 3,424,768 | 2,280,704 | 13 |
| Documents 2,048 | Seeded | 3,424,768 | 13,910,528 | 15,485,184 | 65 |
| | First conversion drained | 8,667,648 | 20,201,984 | 18,107,648 | 97 |
| | Second conversion drained | 8,667,648 | 22,299,136 | 18,107,648 | 97 |
| | Third conversion drained | 8,667,648 | 22,299,136 | 18,107,648 | 97 |

All drained snapshots have zero retired resources. Tracker's second conversion renames its u8 field without changing width. Document second/third conversions rename the optional summary field without changing width. Every document's exact Blob and full 1 KiB content is verified after all three conversions, and every catalog/folder alias pair is verified after the first.

This establishes actual reuse. At 2,048 tracker rows the first conversion leaves **8,060,928 globally free retained bytes**, then the next conversion and doubling ordinary population need no new arenas or descriptor pages. Knowledge base's second conversion stages two generations of the **larger** record layout, so it can need one more stable high water even though final allocated/live counts stay unchanged; the third conversion then reuses it. “Second upgrade grew” alone therefore would also be insufficient evidence of a leak. Arbitrary larger requests can still be limited by fragment classes, placement and group ownership; these probes do not prove all future allocations fit.

## Where the staging bytes go

The actual actor installer uses persistent `UpgradePlan::begin` and repeated `step`, then drains retirement; it does not use the separate atomic API. See [actor.rs:88](/srv/shared/code/icrustmem/ver1/crates/cdk-rsx-store/src/module/actor.rs:88).

Each conversion adds an alias radix leaf and, except the first, a branch. Both request 96 bytes but each occupies a minimum 256-byte block: approximately **512 bytes per converted source**. The job records each new target and superseded source as separate 40-byte entries, again 256 bytes each. Retaining each target from the job adds an ownership edge and usually a radix branch, another ~512 bytes per target. Therefore persistent alias/ledger/pin bookkeeping alone is approximately **1,536 bytes per changed resource**, before replacement payloads/maps and descriptor pages. Sources: [engine.rs:9](/srv/shared/code/icrustmem/ver1/crates/cdk-rsx-store/src/module/upgrade/engine.rs:9), [set_alias:92](/srv/shared/code/icrustmem/ver1/crates/cdk-rsx-store/src/module/upgrade/engine.rs:92), [Job::record/capture:857](/srv/shared/code/icrustmem/ver1/crates/cdk-rsx-store/src/module/migration.rs:857), [ownership index allocation:233](/srv/shared/code/icrustmem/ver1/crates/cdk-rsx-store/src/storage/graph.rs:233).

This is directly measured at the 2,048-row Ready boundary:

| Allocated category | Tracker | Document probe retained |
| --- | ---: | ---: |
| Engine kind 42 | 1,049,344 | 1,050,112 |
| Job kind 41 | 2,102,528 | 2,103,552 |

For tracker, Job's 2,102,528 bytes comprise 4,102 ledger blocks, 2,051 48-byte ownership-index branches, 2,052 64-byte ownership-edge blocks, all rounded to 256 bytes, and one 2,048-byte job record. The Engine has 4,097 alias nodes plus its header/declaration blocks. These temporary resources disappear after draining. The retained capacity stays at high water.

The tracker probe's first Ready allocated bytes are 13,081,856 versus 4,973,568 seeded. Its additional target Objects and map, Engine, Job, and descriptor capacity explain that overlap; after draining only 5,498,880 allocated bytes remain. The full app has roughly 100k changed Cells plus changed owners/maps, so this measured mechanism is large enough to explain its hundreds of MB capacity increase. This is a mechanism attribution and size model, not a claim that a microprobe reconstructed every byte of the uninstrumented app's transient peak.

Allocation groups and private pools are not a hidden multiplicative reservation explanation. Tracker's final group reserve changes by only 16,384 bytes; private slot count/bytes and pool reserve are identical. Knowledge base ends with six fewer groups, 101,376 fewer reserved group bytes, and unchanged private/pool counters. Groups refill in 1/4/16/64 KiB stages, return coalesced extents >=64 KiB globally and trim on retirement; pools return surplus fully empty slabs. They can retain small fragments or partially filled slabs, but do not explain the observed +406/+591 MB growth. Sources: [placement.rs:131](/srv/shared/code/icrustmem/ver1/crates/cdk-rsx-store/src/storage/placement.rs:131), [placement.rs:224](/srv/shared/code/icrustmem/ver1/crates/cdk-rsx-store/src/storage/placement.rs:224), [pool.rs:326](/srv/shared/code/icrustmem/ver1/crates/cdk-rsx-store/src/storage/pool.rs:326). Buddy release coalesces only compatible free fragments: [storage.rs:2590](/srv/shared/code/icrustmem/ver1/crates/cdk-rsx-store/src/storage.rs:2590).

## Smallest useful changes and acceptance tests

1. **Make Object headroom header-aware.** The narrow candidate is the current power-of-two growth target capped by `allocation_capacity(actual_length)`, the type maximum and maximum payload, while remaining >=actual length. It changes no encoded record/schema or public semantics and can remove the KB class cliff. A broader candidate reserves the whole header-aware class payload (capped by the type maximum), giving one resize per physical class. The latter can initialize more slack without changing physical size: V1 document length508 currently requests512 bytes, while full-class capped reserve would request772. The narrow candidate avoids that extra initialization but can resize twice within a physical class during gradual growth. Do not claim an IC CPU/dirty-page benefit from the physical-space arithmetic alone.

   Cleanup and IC peers reviewed these formulas. Apply the helper only when choosing a **new** allocation's requested extent. It benefits newly converted targets, but does not shrink an existing oversized live object on open/same-width set, or lower backing high water automatically. `allocation_capacity` is a physical-class ceiling; it does not prove an existing allocation's tail was initialized. Keep `Object::replace` reuse bounded by the existing `block_len`, or explicitly initialize and publish any enlarged extent before exposing it. Fixed objects remain capped at their exact size and empty objects still skip allocation. Propagate helper capacity errors through the existing mutation abort path; do not add an unwrap, fallback, independent validation pass or tail exposure. See [replace:261](/srv/shared/code/icrustmem/ver1/crates/cdk-rsx-store/src/object.rs:261).

   Accept with table-driven variable Object/Cell construction and growth around payload192/193,448/449,960/961,1,984/1,985, exact powers of two and MAX_ALLOCATION; assert physical class, declared initialized extent, no unnecessary growth within that declared extent, values/revisions/reference multiplicities, identity preservation, and returned old-block reuse after replacement. Cover mixed-record setters, empty values, fixed objects and type maxima. For Documents cover 0..8 full-width editors, None/Some summary and Blob adoption. Compare gradual append/grow workloads and total initialized/copied bytes for the two policies. Then build actual wasm64, validate unchanged domain/rollback behavior, and measure one focused populated upgrade's capacities/instructions/region activity. **No candidate results were measured here.**

2. **Avoid persistent generic host continuations during synchronous actor installation.** Keep owner-local converters and alias-once semantics but use a compact transient alias table/work stack and installation-scoped created/disposal bookkeeping. The IC already retains the active execution across DTS slices and rolls back a failed install, so a durable Job/cursor is not required solely for DTS. This could avoid ~1.5 KiB per changed resource of the measured Engine/Job structures and their allocator traffic. It does not by itself eliminate source-plus-target records or duplicated resource descriptors. The current 14 MiB transient allocator is a real limit: replacing the radix index with an unconstrained Rust BTreeMap is not an adequate design. Consider compact same-store local IDs, bounded pages or streamed/traversal-local bookkeeping with explicit alias guarantees. An alternative with less semantic change is compact private-pool storage for persistent alias/ledger records; it reduces minimum-block waste but keeps the bookkeeping/traversal policy.

   Accept with opaque nested owners, recursive types, repeated/shared aliases reached through multiple maps, adopted stable/retained Blobs, exact once-per-source conversion, conflicting-target rejection, removed subtrees, failure after substantial target writes and failed-install rollback, DTS suspension/restart, near-14-MiB scratch pressure and repeat conversion reuse. Keep source read-only, new constructors restricted to their own new resources, atomic root activation and complete retirement. A deliberate different-host resumable migration contract must be assessed separately; this prototype needs no compatibility adapter for the old internal install path.

3. **Descriptor-page policy is a secondary design issue.** Slots are reused and the observed permanent growth has a coherent maximum-concurrent-resource explanation. Releasing/moving descriptor pages is not a small allocator tweak: durable ResourceIds encode immutable page locations and a free-slot chain spans those pages. First reduce unnecessary concurrent descriptors or staging. If descriptor reclamation is later designed, qualify stale handles, serials, slot free-list integrity and reopen/rollback; do not add a global scan or more runtime validation merely to shrink a counter.

## IC interpretation and remaining limits

The IC research peer cross-reviewed the capacity/headroom interpretation. Retained Store exposure is a subregion of linear memory; stable capacity is the stable backing. Public capacities cannot shrink during the instance, and KEEP preserves the high water. Allocation counters overlap them. These receipts and native probes measure neither RSS, physical resident pages, dirty-page sets, IC instruction bills nor the original app's transient upgrade peak.

The pinned PocketIC 16 IC source preserves paused execution rather than invoking a new application callback per slice: [DTS waiting thread](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/canister_sandbox/src/dts.rs#L152-L157), [slice resumption](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/canister_sandbox/src/dts.rs#L251-L268). Checkpoint abort/restart and install rollback still require dedicated acceptance coverage; they do not require saving a committed migration prefix between ordinary messages in the actor install path. The peer's full pinned-runtime interpretation belongs in the adjacent `ic-runtime/` report.

The exact full-app pre/post residual categories and free-fragment distributions remain unknown. The unchanged-SDK probes establish the source mechanism, object class cliff and actual repeated/later allocation reuse at two sizes. They do not prove candidate performance, a production-size capacity ceiling, or all future allocation shapes.

Reproduce the native evidence with the pinned environment:

```bash
source ver1/tools/env.sh
CARGO_BUILD_JOBS=3 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 \
  cargo run --manifest-path research/experiments/2026-10-17-trial-investigation/upgrade/Cargo.toml \
  --target "$ICRUSTMEM_HOST_TARGET" --offline \
  > research/experiments/2026-10-17-trial-investigation/upgrade/native-results.json \
  2> research/experiments/2026-10-17-trial-investigation/upgrade/native-run.log
python3 research/experiments/2026-10-17-trial-investigation/upgrade/summarize.py
```

The final run passed all census, value, ownership-alias, Blob-identity/content and drained-retirement assertions. [toolchain.txt](toolchain.txt) and [sdk-revision.txt](sdk-revision.txt) record the compiler/revision used.
