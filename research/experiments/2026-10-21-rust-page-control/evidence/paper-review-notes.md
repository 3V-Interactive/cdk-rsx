Publication navigation: [file manifest](paper-review.manifest.json), [evidence packet](paper-review.tar.xz), [offline verifier](../verify.py). The exact original note is packet member `paper-review/review.md`. This presentation copy remaps local Markdown links to the manifest; its commands and paths retain original provenance. See [publication errata](publication-errata.md) for qualifications.

# Independent compiler, semantics and coverage review

Review date: 2026-10-21. Reviewer is independent of the four initial experiment
authors. No production source was changed. The user's
`game_of_compute_and_memory.md` was neither read nor hashed.

## Initial and V2 draft findings

The V2 draft's raw, allocator and RSX numerical tables match their retained
results. No unsupported assertion that Rust scans a whole heap remains. The
separation of raw protocol floors, typed SDK endpoints, capacity, ordinary query
tracking and composite query behavior is sound.

1. **Collection averages need an explicit denominator (high confidence).** The
   table uses rounded arithmetic means across 32 separately executed calls. The
   fragmented and churned rows perform 32 lookups inside **each** call. For
   fragmented global/pool trees the exact means are 6,124,913.0625 and
   3,809,913.0625, not the separately retained single-call control's 6,034,815 and
   3,954,815. The 38% and 49% reductions are correct for the reported means.
2. **Representation comparisons have narrower semantics (high confidence).**
   The split-value prototype removes only its index entry and preserves the old
   value. Reinsertion appends another value. Logical lookup replies agree, but
   churn/reclamation behavior is not equivalent to ordinary maps. The V2 draft
   now states this. The deterministic fixed DefaultHasher is a controlled
   placement workload, not RandomState or adversarial hash-security qualification.
3. **Inspected stack layouts are bounded examples (high confidence).** Changing
   linker stack size demonstrates physical placement for these exact shallow
   exports. It does not establish safety for larger live frames, recursion,
   arbitrary dependencies, stack exhaustion or an existing persistent image.
   Actual WAT, live disjoint ranges and emitted loads/stores support the raw
   examples; source array size alone does not.
4. **No obvious allocator UB was found in the tested paths (moderate confidence).**
   The scratch size classes and offsets are aligned and disjoint. Compact free
   lists preserve layout classes, over-aligned runs have separate lists, failure
   preserves old allocation, and scope exit does not reset live bytes. The
   collection domain references a stable boxed Pool that outlives users, with
   fields ordered to drop users before pools. Inspection and bounded tests are
   not a general proof for every allocation history or future implementation.
5. **Most suggested gaps were already covered (high confidence).** Existing raw
   evidence includes std/no_std controls, ordinary local spills, static/stack
   relocation, 64-KiB crossing accesses, sparse versus dense frames, materialized
   versus untouched capacity, first calls, repeated physical calls, and varied
   query cache keys. Allocator tests already cover nested/escaped scopes, scratch
   exhaustion, out-of-scope realloc/drop and failed realloc. Collection probes
   already cover nested String non-propagation and explicit nested Vec/clone
   propagation. Duplicating those would add little.
6. **The useful remaining copy/initialization gap was authorized and measured.**
   The bounded additional matrix is retained under `../copy-review/`; its notes
   give complete calls and Counter0 intervals separately. Host argument copying,
   Rust's prepopulated-source copying and zero generation intentionally provide
   different input semantics. Identical measured zero bytes do not make them
   substitutes; a retained nonzero-request counterexample makes that explicit.

## Measurement interpretation

Each physical call resets tracking, so cross-call fees cannot be amortized as
though separate requests were a loop. The original matrix establishes this
directly. Changed query arguments/callers plus expected execution-row counts
address cache reuse. Wasm scalar locals and globals are outside tracked linear
memory; LLVM's linear stack, emulated TLS and static buffers are not. Host imports
can touch protected buffers without guest loads/stores.

Counter0 reports debit intervals, not a perfect source-instruction interval:
prepaid blocks can cross the counter boundaries. The additional copy probe
therefore retains exact profiles, full API/bulk/page ledgers and complete totals.
Its diagnostic record adds a common dirty region outside the timed kernel, and
its two counter calls are also part of the complete endpoint. No no-op subtraction
or residual is labeled pure CPU.

Candidate SDK hypotheses remain in worktrees. Focused native/lifecycle evidence
does not establish integration into main, arbitrary payload/code-layout behavior
or complete Heavy16 qualification. The V2 draft correctly keeps these boundaries.

## Complete-draft review

The complete paper at SHA256
`9172f29a7dbbeedae3daee067912eff06a12700def6980ca7d725c2483e41e6e`
passes this independent compiler/semantics/coverage review. The copy table,
non-equivalent input semantics, initialization qualifications, diagnostic fee
and Counter0 caveats match the frozen additional probe. The rollback section
agrees with the separate gap review: trap attempts complete with discarded
state; ordinary query rows use `not_applicable`; only the 34 checked touched
growth attempts demonstrate successful growth before rollback. Existing raw
author query terminology needs the separate publication erratum, not silent
rewriting of frozen notes.

The collection table now states rounded means and operations per physical call,
and includes losing single-lookup controls. Fixed-hasher security, split-value
reclamation, bounded stack placement, startup layout compatibility and limited
SDK lifecycle qualification are explicit. No substantive blocker remains for
publication as a bounded experimental study.

## Final approval

**PASS for publication of the final paper at SHA256
`4d933c831f7fe810b7078bee6a9339a21fc3f0179d64ebcc01622cf5a6878dfa`.**

I reread the full final paper and independently calculated all 18 crossover
percentages from retained exact instruction totals. They match its table after
rounding. The follow-up has 768 fresh measured calls plus 384 reused frozen
calls, not 1,152 newly executed calls. Each point averages 32 physical calls;
2/4/8/16 lookups are fresh and 1/32 reuse their frozen controls. Exact population
stats and capacity match; the documented one-lookup branch differs from the
multi-lookup branch but selects the same first key. That distinction does not
invalidate the matched global/pool comparisons or justify a universal threshold.

The first cheaper sampled pool point is two lookups for the interleaved and
churned histories; every sampled clean point loses. The additional 13.4–13.6 MiB
capacity is retained as a cost. The paper treats this as a conditional curve.
The first collection table now says only rows labelled 32 lookups perform 32
operations per call, avoiding a contradiction with its one-lookup controls.

This approval covers compiler/semantics/coverage and the paper's interpretation
of the reviewed evidence. The separate evidence packager owns publication-link
completion, archive inventories and offline verification. No production
integration, universal allocator safety, arbitrary stack depth or complete RRT
qualification is approved. No further experiment or content change is requested.
This review and its receipt are now frozen for packaging.
