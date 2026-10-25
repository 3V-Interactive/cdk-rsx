# Minima optimization experiment — 21–22 October 2026

**Accepted Minima-only complete instructions fall 74.1334%, with all 32 paper
rows improving.** The main paper/core/sketch independent gates pass. SDK/Store
source is restored to original `9ede538d`; both installed and raw RRT modules
exactly equal qualified controls, so their existing Heavy16 results are reused
without a new Heavy run.

The [benchmark](../../benchmarks/minima/optimization-2026-10-21.md) and
[exact JSON](../../benchmarks/minima/optimization-2026-10-21.json) own numeric
comparisons and interpretation. [Evidence instructions](evidence/README.md)
cover standard split tar/SHA inventories. The
[historical paper packet](../2026-10-21-minima-paper-collections/evidence/README.md)
is reused by link/hash; historical source archives are not duplicated.

## Selection, method and cost model

Selected code/test source `954070d9` keeps compact A+B authority, byte-aligned
initialized scratch, narrow range reads, exact sketch math/hash improvements,
a private Global two-buffer pool and fixed graph-prefix preparation inside the
measured endpoint. Original SDK/Store/public APIs remain; every shared runtime
experiment is rejected. The pool owns 8 KiB payload per actor plus metadata;
startup/init cost is not separately measured. Actual KEEP/drop passes.

Main paper Wasm `07d86d24…` and matched-trial `117b917c…` are distinct artifacts
with separate source/class/runtime receipts. Their separately retained primary
statistics/replies match. Canonical full-paper baseline is 6,028,095,398;
matched baseline-v4 is 6,028,095,402. Matched noop remains 483,273 complete /
480,000 heap. The equal-weight 32-case matrix is not a deployment frequency model.

The preserved trial driver (see [packet instructions](evidence/README.md)) uses
fresh populated 2048-key actors, Rateless reset before setup/progress, 32 first
calls, 32 varied calls for each case, 32 noops and four bounded profiles: 69
traces/1092 committed updates per matched trial. Complete endpoints include
protocol/Store/work/reply/cleanup. Body intervals and page fees overlap; neither
is subtracted as a CPU floor.

Pinned IC: PocketIC16.1.0 SHA `2e1dae35a83d8169533630c06fb0a7cb4086f71fa10fa60a5fd4137ea5f3672f`.
Growth/tracked regions are 64 KiB; logical stable first-read bookkeeping is 4 KiB.
Access/write each cost 80,000 per tracked region. Direct copy requires the whole
source range untouched; destination alignment does not gate it and copies still
pay API/destination work. Earlier committed calls do not warm later executions.
All 13 final profile ledgers reconcile, with 720k common scalar fees; Aeris removes
four additional old regions. Exa final stack attribution reaches the cap, while
all ledgers remain complete. Bytes, provider counters, touched regions, capacity
and non-heap-page remainder are distinct observations.

## Evidence and correctness

[Authority index](notes/authority-evidence-index.md),
[accepted summary](notes/accepted-cohort-summary.md),
[IC reviewer index](notes/final-ic-review.json) and
[operator index](notes/operator-index.json) pin final immutable receipts.
Paper/core/sketch cover 10,880 primary + 78 profile + 32 IO replies, 452 raw traces,
11,023 committed executions and 18 lifecycle stages. All independent audits and
owned-server teardown pass. Native 229 unit + 30 integration + 15 doctests (one old
ignore), four accepted fixture tests and seven host tests pass. Sketch 150
same-fixture rows all improve without page changes; no core speed comparison is
claimed against its older different fixture.

The [source review](notes/selected-minima-only-source-review.json) and
[source equivalence](notes/accepted-source-equivalence.json) pin all 20 selected
code/test files. [Current-source audit](notes/accepted-source-current-audit.json)
checks 450 project inputs: 449 match, only the documented post-gate collection
README differs. [Documentation delta](notes/post-qualification-docs-delta.json)
preserves original and corrected hashes. Gate PASS applies to exact frozen
artifact sources; no stale current-path bypass is claimed.

Ownership/full generations/bounds, encoded runs, register/hash bytes, immutable
weights and likelihood interpretation are retained. [Sketch notes](notes/sketches.md)
include prepared XXH64 proof, conservative skip inequalities, exact recurrence,
ordered sums, fixed-point stopping and the native/Decimal boundary audit.
[Ranges](notes/ranges.txt) retain cross-node/compression and refetch limitations.
[Workspace notes](notes/workspace.md) retain lifetime, initialization and allocator
experiments. No duplicate-key cache or substituted sketch mechanism is used.

## Historical variants and failures

The frozen 14 matrix, rejected shared-final and accepted cohorts remain separate.
Authority A alone saved 0.054631%; alignment alone was negligible. Heap scratch and
isolated stack loans regressed. Full C/D/E metadata lost to minimal A+B.
Combined-v3 contains rejected lazy SDK code and is an intermediate. Cached
Global/Nyxus tie before placement; placed Nyxus changes fees but loses three
graph rows. Inline codec saves populated instructions while worsening noop.
All shared runtime candidates regress complete Heavy16; original SDK/Store is
restored in the accepted source. Detailed page/latency/capacity costs stay in the
benchmark JSON and frozen notes.

[Failure notes](failure-notes.md) preserve setup traps, ABI admission/prototype
errors, first Heavy launcher failures and mixed-debug compiler-class rejection.
The corrected accepted trio has identical compiler settings; no safety waiver.
The [preserved-input index](preserved-inputs.json) inventories small patches and
failures, including the untested deferred sketch batch/score idea.

No builds, runtime calls, source/app changes or commits were performed by the
publisher. Packets use ordinary tar hardlinks, split, cat and sha256sum; targets,
caches, whole clones, executable copies, server state and the protected draft
are excluded before hashing.
