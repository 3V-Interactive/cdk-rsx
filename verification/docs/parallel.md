# Parallel verification workflow

Develop proof components in isolated worktrees and integrate them after reviewing
source correspondence, contracts and original qualification records. The
[foundation map](foundation.md) owns current coverage and gaps;
[architecture](architecture.md) explains source selection and admission; the
[active batch](parallel-batch14.md) owns assignments and acceptance targets.
Use at most five active agents, including the integration owner.

## Agree on component contracts

Identify each component's actual production source, preconditions, exported
claims, supplied lower laws and unproved dependencies before splitting work.
A provisional interface helps write a caller but is not a verified dependency.
Qualification must consume the checked producer or explicitly qualify the
cross-verifier boundary. Keep active specifications and reproducible harnesses
in `verification/`; dated investigations and review findings belong in root
`research/verification/`.

## Isolate mutable state

Start from a recorded clean unified repository commit. After creating a
worktree, verify that `git rev-parse --show-toplevel` equals its intended path.
The SDK source is already tracked in that same commit.

Each worktree owns its Cargo homes, targets, solver caches, configuration,
staging directories and leases. Share only immutable, identity-checked tool
installations. Component workers do not install, update or repair shared tools.
Keep verifier environments separate from the product compiler; read the
[verification instructions](../AGENTS.md) before running a tool.

## Review and integrate

1. Freeze source before qualification. Record complete source and tool
   identities, target, assumptions, bounds, commands and remaining gaps.
2. Run the component's admitted actions and designated negative controls.
   Require complete obligation inventories and source correspondence; native,
   installed IC and formal scopes remain separate claims.
3. Independently review the actual producer, original artifacts and imported
   contracts. Do not replace source review with a green solver summary.
4. Integrate related source, manifests and concise findings together. Run the
   combined checks with fresh inputs when dependencies or proof tooling change.
5. Preserve unique authored source and useful findings before removing a
   worktree. Confirm its root, processes and leases; never remove another
   process's live state, output or immutable installation.

The repository [test harness](../../docs/testing.md) selects runner-unit checks:

```sh
python3 tools/test.py run --suite verification --jobs 4
```

Some admission tests require a committed clean checkout. These unit tests check
verification tooling; they do not rerun product proofs. Actual proof commands
and their qualified scope belong to each component's specification.

The [original batches 1–5 record](../../research/verification/qualifications/batches1-5.md)
retains the earlier assignments, source identities, qualifications and cleanup
history. Later [qualification checkpoints](../../research/verification/qualifications/README.md)
remain historical records rather than fresh evidence for this checkout.
