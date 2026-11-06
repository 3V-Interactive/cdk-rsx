# CDK verification

Formal verification plans, specifications, proof harnesses and verification tool
runners live here. Product implementation stays in the SDK. Verification should
preserve production algorithms, layouts and instruction costs.

The current [verification priority](docs/memory-integrity.md) is running-memory
integrity and data-preserving synchronous migrations. Advance those tracks in
parallel; full data-structure functionality and Ashroot follow their memory
ownership foundations.
The [tenth batch](docs/parallel-batch10.md) records eight independently reviewed
memory and migration workstreams, their source identities and remaining gaps.

Start with the [bottom-up foundation map](docs/foundation.md) for the complete
dependency order and next proof producers. The [post-batch-8 proposal](docs/next-batch9.md)
selects ten small ownership/runtime contracts and ready reserves. Its
[research packet](research/experiments/2026-11-06-after-batch8/README.md)
records the source audits and peer-review corrections. The
[previous proposal](docs/next-batch8.md) retains the batch-8 assignments.
The [ninth batch](docs/parallel-batch9.md) records ten reviewed component
contracts, their qualification and integration, and remaining ownership/target
boundaries. Each result retains its actual source identity and conditional scope.
The [current proof scope](docs/page-authority.md)
covers 25 actual page-pool
methods, their checked guarantees and remaining physical/target boundaries.
The [parallel report](docs/parallel.md) records source identities and integration.
The [eighth batch](docs/parallel-batch8.md) records all ten merged workstreams,
four independently reviewed repair lanes, the passing six-role integration
check and 664 passing verification-tool tests. The [seventh batch](docs/parallel-batch7.md) records ten scoped follow-ups,
their integrated checkpoints and remaining proof boundaries. The [sixth batch](docs/parallel-batch6.md) records ten merged provider,
allocator, stable-memory and retained-region workstreams and their exact limits.
The fifth-batch [component replay](docs/workstreams/component-replay-batch5.md)
preserves the repaired-tool component results separately from core acceptance.
The [runtime-fix ledger](docs/runtime-fixes.md) separates implementation fixes
from repairs to proof tools and harnesses.

The new foundation checkpoints cover [native byte windows](docs/workstreams/physical.md),
[buddy metadata transitions](docs/workstreams/buddy.md),
[local slab lists and ordinary-Heap class-zero slots](docs/workstreams/slab.md), and
[stable capacity and adapter growth](docs/workstreams/stable.md). Their notes
separate checked local effects from still-open provider and global ownership
contracts. Experimental Kani function-contract reuse is currently
[unqualified](docs/composition.md).

The earlier checkpoints add a [native split-byte resource pilot](docs/workstreams/provider-resource.md)
and [coalescing steps with a separate partition model](docs/workstreams/buddy-induction.md).
Independent maximum-effort reviews by [Astra](docs/reviews/astra-foundation-20261104.md)
and [Claude Fable 5.1](docs/reviews/claude-foundation-20261105.md) guide the next
handoffs. The [report inventory gate](docs/report-inventory.md) and
[Kani input authentication](docs/workstreams/kani-provenance.md) address the
reviews' concrete qualification gaps.

New Claude review runs use **Opus 5.5 at maximum effort**. The
[final admission review](docs/reviews/opus-admission-final-batch6-20261105.md)
records its bounded source-only scope and the follow-up format repairs.
Historical Fable reports retain their original model, scope and source identities.

The fifth batch adds [usable fixed native byte resources](docs/workstreams/resources.md)
and the actual [Store initialization handoff](docs/workstreams/initialization-handoff.md),
with final merged qualification recorded separately in the parallel report. It also adds [source configuration and target-width checks](docs/workstreams/targets-config.md),
[stable read/write checks](docs/workstreams/stable-bytes.md), and
[diagnostic/report admission repairs](docs/workstreams/gate-hygiene.md).
The [allocator refinement](docs/workstreams/allocator-refinement.md) checks the
actual coalescing loop with owning clients; [global bin checks](docs/workstreams/global-bins.md)
cover both heap policies and a separate conditional history model. Complete
allocation/release and physical span ownership remain open.
The [indexing](docs/workstreams/index-frontend.md) and
[restricted permission-place](docs/workstreams/perm-place-frontend.md) frontend
extensions have effect-order and pointer-capture rejection controls. The final
audit's index evaluation-order and permission-callee repairs, native witnesses
and fresh qualification are tracked in those notes. Independent maximum-effort
[Astra](docs/reviews/astra-foundation-repairs-batch5-20261105.md) and
[Claude Fable 5.1](docs/reviews/claude-foundation-repairs-batch5-20261105.md) repair
reviews retain the exact source identities and open boundaries.
The [interim handoff audit](docs/workstreams/handoff-audit.md)
records the conditions still required by the active resource/initialization work;
it is separate from the final independent reviews.

The [engine checks](docs/workstreams/engine.md) cover actual buddy bitmap and
local bin effects; full allocation histories remain open. The
[platform checks](docs/workstreams/platform.md) separate numeric wrapper proofs
from physical permissions and real target compilation. Use
[composition](docs/composition.md) before reusing a contract across layers or tools.
The [physical byte checks](docs/workstreams/physical.md) qualify selected raw
read/write bodies in an owned native window. Fixed native resource construction
is covered separately above; built-in Vec/Wasm and moving growth remain open.
The original [assessment](docs/allocator.md) and [pilot](docs/allocator-pilot.md)
preserve the research and explicitly unqualified experiments.

## Organization

- `docs/`: maintained scope, tool assessments and explanations of proofs.
- `research/experiments/`: dated source audits, feasibility studies and next-batch material.
- `proofs/<component>/<tool>/`: executable harnesses, specifications and proof
  source, added when the corresponding proof is implemented.
- `tools/`: shared verification runners, added when needed.
- `tmp/`: ignored solver output, counterexamples, generated translations and logs.

Keep a specification beside the proof that consumes it. Prefer direct use of
production source; a separate mathematical model needs a checked connection to
the implementation. Each implemented proof must state its exact scope, bounds,
assumptions, pinned tools and reproduction command. A plan, a bounded result and
an inductive proof are different claims.

Verification tools run separately from the production compiler. Proof-only
annotations or harnesses must not add runtime checks, allocation or stored
metadata. Source changes still need the usual compatibility and performance
checks. Keep useful findings in Markdown and generated output untracked.

Ordinary Kani runs require the integration owner's separately provisioned
`verification/tmp/kani-fixed-home`: the official release with exactly one
reviewed, content-pinned CBMC replacement. The [admission guide](docs/workstreams/kani-provenance.md)
describes that boundary. The runner is read-only and provides no setup command,
installation path or fallback to the original backend.

From the repository root, validate this documentation with:

```sh
python3 tools/check-docs.py
python3 tools/research-index.py --check
```
