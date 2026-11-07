# Runtime risk priorities after batch 12

Reviewed on 7 November 2026 at factory
`9303c47e54c4b4e9f0e90d57cd9b23cad938e1dc`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. Four subagents inspected actual
source and the existing proof scopes; integration independently checked root
backing, generated publication, physical recovery and selected Store/Minima
bodies. This is research, with no new proof execution or product change. No
additional runtime defect was confirmed; the fix counter remains **2**.

The ranking estimates where interacting runtime invariants and weak testing
oracles justify more formal work. It is engineering judgment, not a measured
bug probability. Many local steps already have actual proofs and native tests.
The missing contracts below are their remaining joins or distinct source paths;
they do not invalidate the [batch-12 results](../../../docs/parallel-batch12.md).

## Ranked remaining guarantees

| Rank | Target | Exact missing guarantee and reason to prioritize |
| --- | --- | --- |
| 1 | **Dirty owning Store completion** | Real record guards, decode/cache miss, pending retirement, dirty flush, natural snapshot destruction and provider completion agree. A stale snapshot can survive an apparently correct edit and affect later storage reuse. B12 proved a supplied clean read and natural cleanup, not this dirty write path. |
| 2 | **Hylix eviction/refill through failure** | Actual shared map, FIFO, dirty positions, pinned payloads and backing bytes remain coherent after victim publication, partial refill failure, retry and finish. Metadata proofs and finite native failure histories do not establish the shared representation invariant. |
| 3 | **Populated module conversion and recursive retirement** | ChildMap entries, directory parents and pending owners agree; a complete migration preserves adopted owners and retires omitted descendants once with the correct type-specific destructor. Separate B12 tails with supplied prefixes/empty phase maps do not establish this common populated trace. |
| 4 | **Consuming tree migration with allocation reuse** | The recursive target builder consumes the exact source sequence while protecting every unread source block. Different row layouts change tree capacities; target/mapper allocations may reuse exhausted source nodes. B12 proves the source cursor conditionally, not the consuming builder/resource join. |
| 5 | **Nyxus populated slab/span ownership** | Free chains, bump suffixes, live slots and partial lists agree through full/partial/empty transitions. Actual issued span ownership must also justify final page return. B12's local ledger assumes cardinality and does not construct authoritative all-ticket or sole-page ownership. |
| 6 | **Packed-tree deletion ownership** | Rotation, merge, separator replacement and root collapse preserve all surviving rows and nested owners. Even a missing-key delete can legitimately restructure/free nodes. Existing native branch tests and generic split proofs do not prove complete deletion conservation. |
| 7 | **Hylix coalescing and descriptor reuse** | Extent chain, free bins, tail, protected metadata and token generations agree through final-slot release, two-sided merge, descriptor retirement and reuse. A local relink/replacement theorem does not establish these allocator histories. |
| 8 | **Minima mixed physical page ownership** | Bulk reuse/fresh growth, collection directories, raw Blocks, the Hylix linear map and automatic retirement partition one physical image. Page-directory sequence and small same-authority proofs have not been joined to the actual mutable wrappers and arbitrary bulk issuance. |
| 9 | **Ashroot actual Hylix row ownership** | Inert decoded snapshots, new input owners and displaced stored owners have distinct lifetimes through refusal, replacement, removal and post-approval failure. Scalar laws and the B12 one-key Entry seam do not execute this stable row-carrier path. |
| 10 | **Ashroot migration indexes and relationship closure** | Rebuild must establish exact target projections and deferred FK validity; separately, reverse-index enumeration must feed the complete cascade/null/restrict frontier. Equal counts and a supplied correct deletion plan do not prove either producer. These are two independent proof cuts. |

Detailed source locations, current exports, dependency assumptions, test-oracle
limits and semantic controls are in the four area notes:

- [Memory and allocator](memory.md): authoritative page/span construction,
  populated slab lists, nonempty resize, real Wasm authority and Vec callbacks.
- [Store and upgrades](store-upgrades.md): dirty records, populated ChildMap,
  fixed app-root backing, conversion/retirement and the final KEEP marker.
- [Stable engines](stable-engines.md): shared cache, coalescing, Minima bulk
  ownership and exact virtual-to-physical byte translation.
- [Collections and Ashroot](collections-ashroot.md): consuming builder,
  deletion, stable row adapters, target rebuild and reverse-graph enumeration.

## Fresh, smaller entry points

The largest risk is not always the best next whole-program solver target.
Complete Store/engine callers have already capped or hit unsupported raw-place,
Cell or dynamic Drop paths. Increasing those bounds or timeouts is not a new
verification method. Useful smaller source contracts include:

1. **Populated ChildMap `take_first`/`clear`.** Prove map removal, directory
   detachment and pending enrollment together, then induct over the untouched
   suffix. This supplies a real dependency for rank 3; B12 adoption's validated
   swap tail is a different operation.
2. **Tree branch-left rotation, then a merge/root-collapse miss.** Preserve the
   exact generic row/child image and supplied owning-edge partition, consuming
   the existing byte-movement contracts and proving the missing generic opening/
   closing phase lemmas. This advances rank 6 without claiming a whole physical
   tree theorem.
3. **Minima HylixMemory cross-page read/write loops.** Prove exact physical byte
   origins, progress and exterior frames under a supplied injective page map.
   Mixed bulk page issuance must later discharge that map's ownership premise.
4. **Actual recursive migration builder.** First connect its `bounds` call and
   distribution to an exact consuming-stream contract, then join it to the
   cursor and a source/target/free resource partition.
5. **Nyxus populated slab link/unlink and nonempty resize guards.** Check actual
   neighbor/list transitions and the two unchanged-pointer reuse conditions;
   separately prove prefix ownership transfer for the moving path. B12's
   supplied-next-allocation suffix does not prove these guards or backend copy.
6. **Actual inline/boxed app-root Storage.** Check initialization before typed
   use, alignment, held callback loans and detach-before-Drop on a genuine native
   object, including oversized/over-aligned/ZST app types. Then relate that local
   theorem to fixed Wasm storage and startup clearing. Existing formal wrappers
   supply RootKey/App leaves; production native roots use another backing.
7. **Ashroot exact producer folds.** Prove migration rebuild establishes indexes
   under an exact traversal law; separately prove every compiled foreign index
   participates in incoming-reference dispatch before attempting full graph
   induction. Neither starts from an already correct output index/plan.

These are candidate assignments, not completed proofs. A first four-worker wave
could take ChildMap, deletion rotation, Minima translation and builder induction.
Integration can then compose their results into the higher-risk paths. Dirty
Store completion and actual shared cache refinement need an explicit feasibility
cut before another whole-object run; they retain their high risk ranking.

## Lower physical frontiers and acceptance

The actual Wasm `ensure_pool`/PageSource world authority, raw VecMemory callback
origins, Rust alias permissions and complete mutable Rc/RefCell/Drop refinements
remain open. They have high consequence but substantial verifier/target-model
obstacles and less evidence of a source error than the interacting paths above.
Native byte equality, numeric ownership labels, source hashes and safe substitute
callbacks do not close those boundaries. SDK sequencing can be proved with
explicit VM growth/pinning/zeroing contracts without claiming to prove the VM.
Real teardown registries and the final KEEP clean marker are another distinct
follow-up, beyond already checked emitted-wrapper ordering.

Each new proof must name its actual bodies, reachable valid histories, lower
contracts and exact semantic negative. Preserve the exterior byte/owner frame;
do not infer physical capabilities from IDs or counts. Reuse checked components
while retaining their premises. Qualify a source-preserving library/dispatch
bridge where needed; do not hide the unsupported operation behind an unchecked
stub or add runtime bookkeeping for the verifier.

Ordinary returned Store errors may finish writes. Conversion ownership failures,
retirement invariant failures and provider publication failures must reach the
fatal boundary. A native caught panic is not rollback. Migrations remain one
synchronous upgrade using DTS, with IC rollback an explicit execution assumption;
no journals, continuation messages or admission-denial migration mode. Prove
and optimize these existing semantics without adding compatibility machinery.
