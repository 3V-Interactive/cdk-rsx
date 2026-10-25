# Allocator inlining — rejected default

Four `inline(always)` attributes expose constant Wasm page-pool geometry to
LLVM. All existing checks remain. The context-free [source patch](source.patch)
applies to `625308c1` with `git apply --unidiff-zero`; canonical `ef6bc370`
produced guest `616f3686…`. This experiment is
not in Main. Runtime source keeps the selected allocator implementation.

## Small forum and exact source evidence

The [107-operation comparison](small/before-after-107.csv) against selected
guest `5b292e68…` passes exact business/protocol and 21 lifecycle checks:
86 cheaper, 20 tied, one costlier by two instructions per sample. All measured
heap-fee totals tie. Installed/stripped Wasm grows 198 bytes; memory-layout and
public Wire metadata match. Existing native gates pass 184 SDK and 136 Forum
tests, with actual compiled SDK constants and a wrong-byte negative control.

Two [private-message profiles](small/private-before-after-2.csv), each returning
20 actual 4,096-byte bodies, save 1,077 static instructions each. Other ledger
components tie, including 1,440,000 heap-fee instructions. Ordinary/profiled
costs match; source dictionaries are complete and physical stacks remain partial.

[Exact opener records](small/page21-openers.json) and
[raw disassembly](small/after-page21-disassembly.txt) explain the unchanged fee.
Before, region 21 first opens at `Pool::claim`'s `max_pages` load. After, the
first opener is `v128.load 1380184`, constructing the transient page header from
a static bitmap initializer. Its source context writes `PageHeader`, but this
particular instruction reads static data. Removing the former opener does not
remove the region's 80,000-instruction access charge. See the
[input hashes](small/inputs.json) and [summary](small/summary.json).

## Full Heavy16 controls

Both engines pass the original exact workload audit: 19,200 workflows, 594,000
steps, 202,800 task attempts, 180,000 endpoint messages and zero traps per arm.
The current PocketIC pin is `6a9a75ad…`. Workload, public Wire and canonical
compiler/build classes match. Candidate live-source verification passes after
execution; before-controls use explicitly recorded archive/reachability reuse.

| Complete workload metric | Nyxus before → after | Hylix before → after |
| --- | ---: | ---: |
| Replicated instructions | 91,441,531,990 → 91,395,596,761 (−0.0502%) | 370,896,428,086 → 370,907,688,275 (+0.0030%) |
| Discarded-query instructions | 8,706,780,754 → 8,704,666,707 (−0.0243%) | 16,749,259,458 → 16,957,294,837 (+1.2421%) |
| Replicated heap-page fees | unchanged | +564,160,000 (+1.0797%) |
| Admission-to-completion p50 | unchanged | 21,600 → 19,800 simulated ms |
| Admission-to-completion p95 | unchanged | 28,800 → 28,200 simulated ms |
| Maximum latency | unchanged | unchanged |
| Allocated stable capacity, 16 canisters | unchanged | +2,621,440 bytes (+0.9606%) |

This is a measured scheduling, computation and capacity tradeoff. The latency
gain is retained; it does not make the increased Hylix instruction/page costs a
blanket improvement. Keep the default unchanged for this instruction-focused
round. Its [completed forum Large comparison](../final-large/README.md) is
separate negative-experiment evidence: small forum savings do not override the
broader RRT/RRts tradeoffs. The original qualification checkpoint below predates
that final forum run.

[All metrics](heavy16/costs.csv), [exact work](heavy16/exact-work.csv),
[qualification and source/closure scope](heavy16/qualification.json) and
[strict verification](heavy16/strict-live-verification.json) preserve the
complete controls. Page fees are included in instructions, not added again.
These are full workload totals, not single-operation costs or a sum of unrelated
means. All control servers closed and their owned temporary state was removed.
