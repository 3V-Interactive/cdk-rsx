# Parallel verification

Proof components can be developed in separate factory worktrees and merged
after their contracts and implementation correspondence have been checked.
Use at most five active agents including the integration owner. Keep the SDK
pin fixed unless an implementation change is separately justified.

## Component boundaries

The continuation from factory `9d6587bf886e6223ada0abcfae68b2a9546f9336` uses SDK
`757bf506bb84c6487d6b367d56bb7f7bed96aea3` and four workstreams:

| Workstream | Responsibility | Contract dependencies |
| --- | --- | --- |
| Lookup | Nearest head/end search and exact containing run | Scalar bit contracts, boundary summaries and concrete partition |
| Validation | Saved-image scanner establishes headers, ownership, partition and summaries | Raw reads and an explicit physical-page-count observation |
| Initialization | Initial formatting, reserved/protected runs and provider permission interface | Existing marker and narrowly stated provider primitives |
| Equality/release | Checked equality transfer and release preservation | Kani producer, model/compiler correspondence, then qualified lookup |

Each stream owns its new proof modules and a concise note beneath
`verification/docs/workstreams/`. Minimal module, runner and result-manifest
registrations can change in its branch. The integration owner resolves those
small shared edits and owns the maintained status summary.

Agree on shared contracts early. A provisional interface helps another agent
write its caller, but it is not a verified dependency. The caller's qualification
must include the actual checked producer or a clearly stated, separately
qualified cross-verifier boundary. Do not merge an assumed high-level algorithm
as though its implementation had been proved.

## Worktree isolation

Create branches from a recorded clean factory commit beneath ignored
`playground/verification-<date>/<component>/`. Immediately check that
`git rev-parse --show-toplevel` equals the intended new worktree path. Initialize
its own SDK submodule at the factory gitlink, using the existing SDK object
repository as a local clone/reference when useful.

The proof runners derive paths from their own checkout. Each worktree owns its
Cargo home, compiler target, Why3 configuration, solver cache, run directories
and leases. These mutable directories must not be shared between agents.
Creusot's source checkout is also private and must pass its ordinary revision,
clean-tree and lockfile checks.

The installed Nix verifier binaries and pinned compiler distributions may be
reused read-only. For this run, each worktree has its own Creusot source clone
and copied dependency registry, while its `nix-result` points to the same
immutable, hash-checked Nix installation. Kani/Verus/compiler installations are
read-only references. Do not run setup, update or install commands through a
shared installation. A new frontend patch is reviewed and built by its owner,
then distributed by its new immutable identity.

All solver output and staged production copies remain ignored. Source paths,
factory/SDK identities and exact inputs are recorded by each new run; a result
from the original checkout is not a fresh proof run in a worktree.

## Review and merge

1. Commit qualified proof source, fixtures, tool changes and concise findings.
   Record preconditions, trust, exact scope, commands, failures and remaining
   gaps in the component note. Do not commit generated evidence.
2. Review the contract against the production body. Check satisfiable inputs,
   boundary cases, intended negative failures and every imported guarantee.
   Saved-state validation must not assume the state it is supposed to validate.
3. Merge the branch here, retaining its commits. Resolve module/manifest edits
   as the union of reviewed components; do not retain abandoned adapters.
4. Run the combined proofs in the integration checkout with fresh staged
   inputs. Require complete result manifests, strict erasure and negative
   controls. Rerun frontend fixtures if the verifier or its patches changed.
   Run the runner tests, documentation checks and research-index check.
5. Stop the component's processes and confirm its leases are free. Preserve
   unique authored source and notes, verify the intended repository root and
   SDK state, then remove the worktree and merged branch. Delete generated run
   output; do not remove another process's live files or installed tool caches.

Production source remains unchanged in this round, so these proof branches do
not claim new runtime instruction or Wasm-size measurements.

## Earlier checkout cleanup

The inactive Tripwire receive checkout at commit
`49225d7fb8ce62d08006c3a9694dbb81c8c87186` was already an ancestor of the factory
base above, with no unique commits or tracked edits. Its only untracked file
was a generated freeze receipt; seven ignored files contained no authored
source. A process audit found no active user. Its worktree and merged branch
were removed; the authored source and report remain in factory history.
