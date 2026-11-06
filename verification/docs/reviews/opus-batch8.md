# Opus source review of batch 8

Actual Claude Opus 5.5, maximum effort, reviewed frozen factory
`b7a223f3cf7f9e1cb6b0d03e1f72a733d84f2402`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. The authenticated CLI request
selected `claude-opus-5-5` and `--effort max`; the successful response reports
that same canonical model. Only Read, Glob and Grep were available, with empty
MCP configuration and no persistent session. Both checkouts remained clean.
This was a source review, not a compiler/prover run or independent reconsumption
of generated results. Slab embedding and the resize fallback were outside this
snapshot; [Astra separately reviewed resize](astra-batch8.md#resize-delta).

No blocker invalidated a stated component result. The reviewer identified
assurance work needed before treating the scoped claim/query runs as a current
composed foundation. No runtime finding was reported; the confirmed counter
remains **2**.

## Findings and disposition

| Priority | Finding | Disposition |
| --- | --- | --- |
| P1 | Claim/query scopes do not replay every transitive producer, and the integration record lacks an exhaustive theory comparison carrying older producer proofs forward. | Fresh full-core qualification and exhaustive comparison to the retained initial batch-8 translation are active in an isolated worktree. A producer contract is not promoted to a freshly proved result by importing it. |
| P2 | The repeated claim caller needs its own false logical control after its actual claims, release and loan rejoin. | An isolated follow-up adds an internal end-of-caller control and refreshes the affected positive scope. Existing wrapper controls remain useful, separate checks. |
| P2 | Current page-authority prose describes the superseded success-only view. | Closed in `636eabf7`: current Runtime-only effects and historical Store coverage are distinguished. |
| P3 | The trusted buddy field projection needs a more precise aliasing premise or raw-parent-derived field loans. | An isolated follow-up tightens the projection and its source audit; general Rust aliasing remains a trusted boundary. |
| P3 | The VecBounds crate adds an unproved derived Clone goal without a matching checked-code leakage guard or explicit extra count. | An isolated follow-up extends the guard and documents that crate's 21 derived files/26 unproved goals. The core remains 20/25. |
| Optional | Bind parsed manifest bytes consistently in stable/Minima/Hylix admission. | Stable and Minima are fixed and freshly qualified by the independently reviewed [admission repair](../workstreams/admission-repair-batch8.md). Hylix retains its freeze-before-parse and repeated identity checks. |

The historical baseline was still retained when root checked it: 215 complete
printed theories at `36f36a66`/SDK16. The review's suggestion to regenerate a
cleaned baseline therefore does not apply. It remains a historical translation,
never a fresh build or a full SMT qualification.

## Boundaries and next connections

The review supports the stated actual-source cuts, same-execution claim frames,
real supplied owners, source-bound controls and separate native witnesses. It
does not prove compiler/verifier correctness, a universal Rust memory model,
IC-world provisioning, whole engines, Store, upgrades or Ashroot.

The next connections run from real provider bounds and callback loans to
RuntimePages/PageSource payload ownership, then buddy/slab allocation and
resize. Stable-world authority, actual Rc/RefCell and map embedding, and Store
physical-module binding remain separate downstream obligations. See the
[foundation map](../foundation.md) for the current scope rather than summing
overlapping component counts.
