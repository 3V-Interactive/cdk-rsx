# Grouped descriptor cache and allocator control placement

The grouped cache and page-aligned allocator pass the SDK behavior and memory gates. This packet records the complete performance table, including slower cases. RRT whole-workload selection is a separate gate; it was still running when this packet was captured.

## Source and mechanism

The independent allocator change is `0b60b8e1`: align the private transient `RuntimeHeap` to 4096 bytes and assert its compiled size and alignment are both 4096. Its 3680 bytes of mutable fields then fit one OS page and one metered 64 KiB tracking region. This changes no saved layout, allocator algorithm or runtime validation. Both canonical Wasms emit the controls at address 1118208, with all three arena control tables in tracking region 17.

The grouped cache retains the original 64-slot index/collision/full-key policy and all dynamic descriptor validation. It lazily allocates eight groups of eight entries through a boxed directory. Successful actor initialization/open drops only derived constructor admissions; normal writes retain the cache. `d2ff07d2` combines that cache with the alignment change. The four runtime/test SDK files in final composition `30620aa9` are byte-identical to `d2ff07d2`; its selected `142dab0e` base adds the already-qualified const SHA, Reactor saved-completion and migration correctness work.

The preceding [heap diagnostic](../heap-address-diagnostic-2026-10-19/README.md) isolated the original small heap preview penalty. The grouped artifact selected a free-bin allocation path that wrote an allocator head in tracking region 16; the control used the top path. Live application nodes remained in region 32 in both. This is emitted-path evidence, not a replica page-fault trace. The alignment change places all mutable allocator control fields together. No speculative successor-write elision or allocator policy change is included.

## Populated application gate

Each arm uses fresh canonical native Candid and Wasm builds, the existing typed client and observer, sizes 100 and 100000, and three trials: 96 rows, 288 intervals and 2568 actual calls. Population commits before measured intervals. The existing snapshot/no-op sequence is unchanged; no prewarming or no-op subtraction is introduced. All outcomes, inspected state and reported memory match.

| Arm versus selected `f1a1804f` | Retained instruction sum | Stable | Heap | Upstream |
| --- | ---: | ---: | ---: | ---: |
| Alignment only | exact | exact | exact | exact |
| Grouped + alignment | −0.52664% | −0.67084% | −1.86189% | exact |

Final composition `30620aa9` is identical to `d2ff07d2` in every sample's whole instructions, no-op, cycles, actions, outcomes, state and memory. All three arms' source guards remain unchanged. Alignment-only's independent exact result distinguishes the general allocator placement change from the cache effect.

Five heap case/size rows remain slower with the grouped cache: N100 preview available/missing and the mixed sequence add 449 instructions each; N100 preview-distributed32 adds 14368 (449 per call); N100000 transfer-distributed32 adds 80000 across the 32 calls, +0.14673%. These are retained in the raw tables and were accepted for further RRT qualification, not called zero regression. All retained and stable rows improve.

## Complete-endpoint collection API gate

The encoded collection API screen covers all 1024 cases, 13 families and both placements at N100. All 1026 messages' outcomes, 2052 step-memory boundaries, 26 DIDs and 52 observer preservation checks match. No family or placement was removed. Complete-endpoint instructions and cycle charges are separate measures.

| Measure | Selected control | Grouped + alignment | Change |
| --- | ---: | ---: | ---: |
| Complete-endpoint instructions | 1,258,495,626 | 1,251,516,227 | −0.55458% |
| Cycle charges | 9,642,763,252 | 9,628,804,454 | −0.14476% |

Every cohort total improves, but 96 individual cases are slower. Six stable radix full-cursor cases each add 24498 instructions, about +2.02% for the whole endpoint and +6.5% for the body. No case exceeds +5% whole-endpoint cost. The full positive table, inner counters and all memory rows are archived; aggregate improvement does not erase those cases. The previous material Cell/Blob population penalties are absent.

The control raw result is reused by SHA256 `545ba7f7f90c698956b4c1d9042309f3059c2586a1f924195800ce55714aab42`. Its earlier documentation-only publication recovery is separate from the completed execution. The candidate has fresh artifacts and current-checkout content fingerprints, including the derive macro and Store/Collections dependency links. The twelve host orchestration differences are verified against the reviewed runtime-checkout-root and grouped-builder commits; canister workload sources are unchanged.

## Safety and evidence

The focused platform gate passes 20 tests. Both canonical Wasm builds execute the unconditional layout assertions. The independent actual-IC [17-case lifecycle packet](../../../../ver1/research/experiments/allocator-cache-alignment-ic/README.md), commit `8b737921`, passes warm/collision/root admission, late trap without reopening, two KEEP upgrades, saved-contract rejection, stale/incarnation reuse, ValueSlot aliases/fallback and bounded reclamation. That fixture pins SDK/tool/config bytes exactly to `d2ff07d2`; final composition pins the same SDK bytes.

`receipt.json` lists every archived member and original path/hash. `evidence.tar.gz` contains raw paired SDK/API results, all slower cases, source and artifact manifests, exact commands, content-cache provenance and independent IC reviews. The diagnostics and lifecycle packet retain their own source identities. These SDK results justify continuing the whole-RRT gate; they do not establish Motoko throughput parity or a literal zero-cost regression claim.
