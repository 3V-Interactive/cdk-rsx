# CDK verification

Verification source lives here; product implementation stays in the SDK.
The priority is preserving running application memory and data through one
synchronous upgrade. Full collection behavior and Ashroot follow their memory
and ownership foundations.

Start with these guides:

| Need | Guide |
| --- | --- |
| How verification runs and how the code is organized | [Architecture and maintenance](docs/architecture.md) |
| Required guarantees and migration policy | [Memory integrity](docs/memory-integrity.md) |
| Current dependencies, checked contracts and remaining gaps | [Foundation map](docs/foundation.md) |
| Current batch and latest reviewed results | [Batch 11](docs/parallel-batch11.md) |
| Previous completed batch and source identities | [Batch 10](docs/parallel-batch10.md) |
| Cross-tool and downstream contract reuse | [Composition](docs/composition.md) |
| Confirmed implementation fixes | [Runtime-fix ledger](docs/runtime-fixes.md) |

A passing result applies to its declared source, target, assumptions and bounds.
Native tests, installed IC tests and formal proofs retain distinct scopes.
Verification-tool test counts are not application correctness percentages.

## Organization

| Path | Keep in Git |
| --- | --- |
| `proofs/<component>/` | Active proof/specification source, controls and reproducible fixtures |
| `tools/` | Runners, source inventories, admission checks, pinned configurations and their tests |
| `docs/` | Current contracts, workflow guidance and identity-bearing qualification notes |
| `research/` | [Dated audits and proposals](research/README.md) |
| `tmp/` | Nothing: local translations, solver reports, receipts, caches and binaries |

Use existing component paths while their source correspondence is maintained.
Superseded callers that have no current runner or reproduction path belong in
Git history; keep their findings and original identities in the scope notes.
Cargo lockfiles and authored solver configurations are required reproduction
inputs. Generated proof reports and copied SDK snapshots are local output.

The integration owner provisions immutable verifier installations separately.
Component runners are read-only: they do not install, update or repair tools.
Kani requires the separately provisioned corrected installation described in
[Kani provenance](docs/workstreams/kani-provenance.md), without setup or fallback.
Keep its isolated environment separate from the production compiler and set
`RUSTUP_AUTO_INSTALL=0`. Use one owner per mutable cache/target; current Creusot
components share a target within a checkout, so run one producer there at a time.

## Checks and history

From the factory root:

```sh
PYTHONPATH=verification/tools python3 -B -m unittest discover -f -v -s verification/tools -p 'test_*.py'
python3 tools/check-docs.py
python3 tools/research-index.py --check
```

Actual proof commands and admitted actions belong to each component's scope
note. Freeze clean source before qualification, independently review original
artifacts, then remove generated output. See the [execution workflow](docs/parallel.md)
and [architecture guide](docs/architecture.md) before adding a runner.
External Claude reviews use **Opus 5.5 at maximum effort**; older reviews retain
their original model and source identities.

Historical checkpoints remain in the [original parallel report](docs/parallel.md),
[batches 6](docs/parallel-batch6.md), [7](docs/parallel-batch7.md),
[8](docs/parallel-batch8.md), [9](docs/parallel-batch9.md) and
[10](docs/parallel-batch10.md). [Review notes](docs/reviews/) and
[dated research](research/README.md) retain their recorded identities; deleted
raw-output paths do not qualify a new run.
