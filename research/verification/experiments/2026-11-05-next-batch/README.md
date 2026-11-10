# Board-wide verification research for the next batch

5 November 2026. Factory `87b7233794da334e03f8fa0b714a9b3cd902efa6`, SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`. Four isolated source audits and
one primary-source tool study gather next-batch material. The
[current plan](../../../../verification/docs/next-batch.md) selects ten dependency-aware tasks.

| Research track | Report |
| --- | --- |
| Physical memory, page authority and targets | [physical.md](physical.md) |
| Buddy, slabs, allocation facade and Nyxus owners | [allocator.md](allocator.md) |
| Stable engines, Store, upgrades, Ashroot and protocols | [upper.md](upper.md) |
| Verifier/runner assurance and qualification coverage | [assurance.md](assurance.md) |
| Alternative verifiers and compiled-target feasibility | [tool-options.md](tool-options.md) |

The reports inspect implementation and proof source, not only documentation.
The assurance track ran two pure admission probes with mocked backends; the
allocator track ran a finite Python geometry survey. No compiler, solver,
model-checker, VM or benchmark was run. No runtime, proof, tool pin or SDK source
changed. Historical executed qualifications keep their original identities.

The concrete new defect is inconsistent receipt/check-out authentication in an
older runner cohort, demonstrated by the pure `physical.run` probe. It does not
show that historical outputs were modified. The known Kani LINK discrepancy
remains unqualified, and manual helper selection remains a documented obligation;
no current omitted helper assertion was found. No new SDK bug was established.

Useful next work connects resource origin, representation and actual callers.
Generic provider growth, complete allocation histories, physical stable-domain
construction and upper-layer ownership are explicit frontiers. Proof counts,
source-known admission, runtime defenses, bounded native tests, separate models
and unconditional engine/application theorems retain different meanings.

Only authored findings are retained. Generated research outputs belong in
ignored scratch and are removed after their findings are preserved.

## Synthesis peer review

The physical and upper-layer auditors independently reviewed the combined plan.
Both caught the same proposed false postcondition: ordinary Heap resize preserves
the copied prefix and retires the old allocation but does not zero its new tail.
The plan now separates that first milestone from the later actual Nyxus
`Allocator::grow_zeroed` contract. This was a planning correction, not an SDK bug.

The physical review also clarified that N3 retains the current raw/zeroing/Perm
trust leaves, and an N5 native owned-page seed may proceed under explicit
std/provider premises independently of N3. N3 does not construct the production
Wasm RuntimePages origin; that remains on the Wasm-world lane. The plan describes
first scoped contracts/feasibility results, not ten end-to-end closures.

The upper-layer peer review confirmed the synchronous DTS/IC rollback policy
and conditional scope of the engine/planner pilots. Its final clarity edits
preserve permitted early Hylix dirty-eviction writes while specifying final
publication ordering, and separate stable-domain authority from linear-memory
Wasm authority. No remaining synthesis blocker was reported by either reviewer.

## Integration and cleanup

The four report commits (`2690e7c4`, `c5503d47`, `e8972e05`, `7e7e1da8`)
were reviewed and merged. The integrated synthesis clarifies the allocator
report's zeroing consumer without changing its inspected implementation.
Documentation checks pass 1,551 local links in 240 current Markdown files;
a separate pass checks 53 local inline links in all eight new planning/research
files, including this research subtree. Research catalogs and whitespace checks
pass. These are documentation checks, not proof qualification.

All four research worktrees/branches and their ignored scratch were removed
after preserving the authored reports, checking exact roots, clean factory/SDK,
merged ancestry, free locks and process references (command lines, cwd,
executables, maps and open files). No research job, compiler/prover run or
research worktree remains. Product/proof/tool source and SDK remain unchanged.
