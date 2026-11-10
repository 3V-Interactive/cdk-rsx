# Verification research after batch 7

5 November 2026. Factory `4e8875c746b7126da51d3e0eb508dddbe4704463`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. Four subagents audited separate
source areas; the integrating agent reviewed Store, admission, Ashroot and
protocol handoffs. Each author owned one Markdown report in this directory.
No research worktree, tool installation, compiler, solver, VM, test or benchmark
run was needed. Product, proof and runner code are unchanged by this research.
Documentation checks are recorded separately after integration.

| Track | Report |
| --- | --- |
| Source/result/tool assurance | [assurance.md](assurance.md) |
| Physical resources, page authority and targets | [physical.md](physical.md) |
| Buddy/slabs, allocation and Nyxus owning values | [allocator.md](allocator.md) |
| Stable authority, Hylix, Minima and engine collections | [engines.md](engines.md) |
| Store/upgrades, Ashroot and protocols | [upper.md](upper.md) |

The [proposed next batch](../../../../verification/docs/next-batch8.md) selects ten first
contracts and records ready reserves. The [previous execution status](../../qualifications/batch7.md)
preserves exact proof, replay and SDK identities. Removed raw artifacts have not
been independently reconsumed in this research; historical counts are not new
qualification or a correctness percentage.

## Findings that change the next batch

- The main work is connecting actual ownership and callers, rather than another
  broad infrastructure round. Complete allocator/engine/Store/Ashroot proofs
  remain open despite strong local metadata and byte-operation checkpoints.
- Two selected runner entrypoints remain outside the common receipt/artifact
  protocol: `target_configs.py` (distinct from N1's `platform_targets.py`) and
  standalone `verus.py::run`. Align them using existing helpers. These findings
  concern host-verification provenance scope,
  not a newly confirmed SDK runtime defect or evidence of altered old results.
- A chainable committed claim needs free/run frames as well as saved validity
  and its exact allocated run. Reuse marking cutpoints in one actual-call view.
- Current successful resize uses ordinary Heap; Nyxus uses HintedHeap. General
  copies must preserve initialization state on both sides, including old
  capacity. `grow_zeroed` is a later consumer, not an ordinary resize guarantee.
- The general slab model must be embedded in actual cell/free-word permissions.
  Existing contiguous partial-slab proofs are better producers than additional
  detached scalar fragments.
- Stable domain authority, Hylix dirty-index coherence and Minima generation/
  page partition are separate contracts. `Shared<M>` retains the sole physical
  provider; exactly one Hylix adapter derives its virtual/page permissions from
  that same owner rather than assuming a second independent stable domain.
- Older broader stable-I/O/lease qualifications keep their original backend
  identities. Refresh the exact producer a new consumer imports, rather than
  relabeling a narrower recent replay or rebuilding every unrelated proof.

Research establishes no additional runtime correction. The confirmed counter
remains **2**. No operational issue descriptions or generated evidence are kept
in this packet.

## Peer-review corrections

The assurance reviewer checked the upper-layer proposals against actual source.
It caught two proposed contract errors: intermediate planner nullable/deleted
sets can overlap before the final filter, and a no-maintenance optimization
cannot be proved from final-set equality alone. The report and synthesis now
use affected-row union accounting, final-output disjointness, old-index coherence
and an erased operation trace/body control. These were planning corrections,
not implementation defects.

Physical, allocator and engine reviewers also checked the ten-task synthesis.
The final plan explicitly guarantees committed-fit success and derives the second
fit from preserved frames; supplies validated sparse metadata and the buddy
partition; separates reserved stride from requested-byte permission; preserves
resize state on failure; and distinguishes Minima owner generations from physical
slot/free-list and page-ticket invariants. Hylix derives its virtual lease while
Shared retains the physical provider. No remaining synthesis blocker was reported.
All reviews were source-only; they add no qualification or runtime fix.

## Validation and retained scope

The maintained documentation check passes 1,668 local links in 259 Markdown
files. An explicit pass checks all seven new planning/research files, including
69 local links; SDK source links use the recorded full SDK revision. Research
catalog and whitespace checks pass. These are documentation checks, not new
proof executions, target tests or independent historical-report reconsumption.

Only the authored reports/proposal and maintained navigation corrections change.
No generated research outputs or disposable worktrees were created, and no push
or deployment is part of this research.
