# CDK verification

Formal verification plans, specifications, proof harnesses and verification tool
runners live here. Product implementation stays in the SDK. Verification should
preserve production algorithms, layouts and instruction costs.

Start with the [allocator assessment](docs/allocator.md): the source boundary,
available tools, proposed properties, trusted assumptions and first proof steps.
The first executable proofs are in the [allocator harness](proofs/allocator/kani/README.md).
They cover native geometry and a small [contract-composition example](docs/composition.md);
they do not establish correctness of the complete allocator.
The [pilot results](docs/allocator-pilot.md) distinguish passing checks from the
remaining page-ownership and platform proof obligations.
The [page-authority work](docs/page-authority.md) adds Verus ownership theorems
and Creusot checks connecting annotated methods to production source.
The [parallel workflow](docs/parallel.md) describes isolated proof worktrees,
contract ownership, integration checks and cleanup.

## Organization

- `docs/`: maintained scope, tool assessments and explanations of proofs.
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

From the repository root, validate this documentation with:

```sh
python3 tools/check-docs.py
python3 tools/research-index.py --check
```
