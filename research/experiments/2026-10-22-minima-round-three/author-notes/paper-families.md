# Paper collection round after b20da386

Base: b20da38610a9717f021a39816e6dca63bc93c960, sparse worktree `worktrees/papers`.
Frozen evidence remains in the preceding study. No SDK/Store or shared hash edits.

## Ranked hypotheses

1. GraphCutset prefix batches. The existing cut32 body repeats overlapping sorted vertex prefixes. Accumulate each selected vertex once, evaluate the unchanged candidate scan at each requested prefix, fetch each source group once. This is a general nested-subset API; preparation/sorting remains measured. Scalar output samples must match exactly for arbitrary graph/seed/vertex subsets, including repeated/empty prefixes and unallocated groups. Scalar remains count1.
2. ExaLogLog coefficient construction. Its t=2 likelihood assigns equal probability to groups of four update values. Count history bits with popcount instead of forming one u128 contribution per bit. Exact alpha/beta integer coefficients, solver and all rank/hash bytes unchanged. No additional scratch.
3. SetSketch/QSketch batches. Reuse page admission/read/workspace and invariant hash lane preparation across keys without retaining exact keys or altering their independent per-register hash. Still O(keys*registers); reject any proposal requiring changed scalar rank rounding.
4. Memento/Aeris metadata. Rank/select repeatedly walks occupancy/run-end words through a generic small-byte reader. Investigate a direct aligned-word path and bounded prepared rank data; retain full corruption/ownership checks and independent metadata/payload nodes.
5. SetSketch corrected/joint estimation. Repeated rank exponentials are expensive. Any reuse must retain exact per-rank exp bits and original register addition order; floating regrouping and approximate lookup tables are excluded.

## Audited lower-priority scope

Ribbon/ZOR/PHOBIC scalar queries have about 14–17k non-heap-page remainder each, and prepared 8-byte hashes already exist. Consider useful grouped reads only if they beat preparation; no forced bespoke change. Breadcrumb scalar remainder is about14k; preserve its exact primary/overflow counts and strict exact-multiset caller requirement. DDS already shares quantile scans; inspect observe/merge overflow preflight. Omni already reads each selected sample prefix once; batching or smaller intersection preparation remains a possible gain. Rateless preserves signed symbols, snapshot identity, work budgets and ties; examine builder/heap copies without changing progress. Memento/Aeris updates currently rebuild complete images and may offer larger update gains than small scalar queries, but any replacement must preserve rejected-input nonmutation and IC fault behavior.

## Measurement limits

Frozen current Main paper32 mix: Graph cut32 remainder4.642M; Q duplicate32 3.714M; Set duplicate32 3.204M; Memento/Aeris range32 ~1.4M. Remainders subtract heap charges only, not all API/stable cost. Native equality is not an IC instruction win. Root owns exact Wasm build/measurement and final selection.

## Frozen native candidates

- `fa4b2a9f`: Exa coefficient history groups,11/11 native tests PASS. Scalar integer oracle covers every maximum and128 boundary/random history masks at P4/8/10/14. Exact alpha and every beta bin match.
- `939ca733`: Graph `sample_prefixes`,8/8 native tests PASS. Arbitrary graph/seeds and vertex lists, deletion, repeated/empty prefixes, foreign roots, invalid prefixes, exact scalar samples and one read/group.
- `afac255e`: Graph fixture adaptation only. Original count1 remains scalar. Counts8/32 construct identical requests and vertices, sort inside the body, invoke batch and restore original request order before the same fold. No graph/path-key special case. Complete costs remain unmeasured.

The native command uses the pinned main Cargo/Rustup environment and content freshness, shared exclusive native.lock, jobs8, locked/offline. No actual Wasm builds are run here.

## Exact batch/dataflow proof

Set/Q batches are register-outer, original-key-order-inner. Each register sees the same key-specific prepared sixteen-byte XXH64 input, uniform conversion, existing rank function and old-rank comparisons as scalar. Thus each intermediate increase and its summed statistic match, not merely the final max. Preparing each second lane once hoists only the seed-independent round of the register index; the shared hash owner pins equivalence. Set uses one conservative cutoff from the initial page minimum: all registers only rise, so this cannot reject any update which scalar could admit. Q keeps its existing per-key weight bound and exact log-domain rank. Weight preflight completes before collection allocation/writes. Empty/capacity/foreign-root cases are explicit. Caller entries are bounded scratch overwritten before use, not an exact-key cache or retained register cache.

Active spans omit only unused register tail bytes: Set LE-u16 uses min(remaining,2048)*2; Q uses min(remaining,4096). All valid bytes are still checked, merged and interpreted. Node/source alignment and stable authority checks are unchanged. Scalar method statistics still count one read/write per used logical node; byte totals now reflect actual payload spans. `ff973c17` passed49 focused sketch tests and5 fixture tests; Set joint tests additionally pin bytes read and unchanged empty-side scratch, Q pins untouched unused workspace tail.

## Deferred ideas, no candidate code

Set rank-value memo was screened as uncertain: the default b=1.001 yields a broad rank distribution, so a tiny direct-mapped memo can incur collisions and little repeated-exp reuse; a large table adds initialized scratch/page risk. No approximate exponent table, histogram regrouping or solver branch changes are included. Rateless sequential SCAN/VERIFY could group adjacent fixed records, but preserving exact work-unit/phase boundaries warrants a separate candidate after current measurement. DDS merge can avoid an all-bin proposed Vec because admitted total-count overflow bounds each individual valid-bin sum; streaming still requires explicit late-read-fault trapping and two scratch spans, so it is deferred from this measured batch. Memento/Aeris direct aligned metadata-word access and batched rank/select are plausible next work but have not been changed. Current query corruption checks cannot simply be skipped for unmatched fingerprints. Ribbon/ZOR/PHOBIC lookup cores already use prepared hashes, byte-packed pilots and bounded reads; no forced source changes. Breadcrumb/Omni/DDS retain their existing exact meaning and paths in this cohort.

## Final frozen handoff

`fa378a1e` adds Set/Q library batches and tests; `aadaed77` separately adapts only their existing fixture count>1 loops. Both prepare actual keys and32 bounded entries inside the measured endpoint; count1 remains scalar. The shared helper is indexed-owner `4a8942ac` (local cherry `67c7a810`); combine the owner's original once, not both IDs.

`batch-final-native.log` PASS:259 unit tests,34 integration tests,12 doctests, one existing unit ignore; paper fixture5 tests in normal and5 in IO mode. Exact batch tests cover repeated/mixed observations, multipage tails, B1.001/2, finite subnormal/max weights, saturation, intermediate scalar increase counts, invalid/oversized workspace, foreign roots and late write-fault traps. Source and fixture are frozen at `aadaed77`; no Wasm build or IC benchmark was run by this agent. `candidate.patch` contains only nine paper-owned source/test/fixture files against b20; shared helper dependency is pinned separately. No new persistent field/layout is included.
