# Prepared composition of three Map experiments

Not selected for this round: the standalone pool screen showed significant
workload regressions. Use the narrower
[packed-branch plus prefix-clear candidate](../2026-10-17-map-packed-prefix/README.md)
for the selected composition. This directory preserves the earlier experiment.

This is an isolated integration candidate, not an accepted implementation or a
measured result. Production files are untouched. It is prepared against
`acbb2d7b46bbf7d06575b63801cc26e57fffd836` so the measurement owner can test a
combination after the independent screens justify it.

The inputs are:

- [Packed branches](../2026-10-17-map-rebalance/README.md): encoded fixed-width
  branch buffers and one shared insertion/rebalance algorithm.
- [Prefix clear](../2026-10-17-prefix-clear/README.md): bounded prefix removal
  within a leaf, stopping at a one-entry deficit so ordinary rebalance repairs it.
- [Right-leaf pools](../2026-10-17-map-pool/README.md): pool eligible split-right
  leaves while preserving an ordinary leftmost leaf and public root.

`manifest.json` records the exact input patch hashes and every affected baseline
and candidate file. `candidate.patch` contains the full composition; `baseline/`
and `candidate/` contain only affected files, with repository-relative paths.
No build tree or alternate runtime is included.

The only integration adaptations are:

- Leaf splitting uses the packed experiment's encoded separator and the pool
  experiment's `allocate_right_leaf` constructor.
- Rebalance keeps the packed branch abstraction while preserving the existing
  left-node survivor. No right-survivor merge is introduced.
- The packed branch writer uses the pool experiment's `NodeId::payload_address`
  helper. Branches remain ordinary allocations.
- Pool tests use `Branch::child(0)`/`children()` instead of destructuring the
  superseded transient vectors. All three experiments' focused tests remain.

Prefix removal counting, reference release, pool allocation/free operations,
extent tags and Store alignment exports are unchanged from their inputs. The
only persisted format change is the pool candidate's Map schema/tag extension.
No compatibility path or migration is added.

The combined patch was checked against the isolated baseline without applying it
to production. It has not been compiled or run. The measurement owner controls
all live source windows and must requalify the combined artifact; passing each
independent screen alone does not establish combined correctness or performance.

The prefix-clear and leaf-pool authors approved their exact semantics, and an
independent integration review verified prefix deficit/count/minimum handling,
ordinary-root preservation, private addressing and exact reconstruction of all
12 files from the baseline, in combined patch
`808396a8cac9894fc0bf74bc889f57a81712b89d365207dec98a6aca8f60f623`.
These are source checks, not combined execution results.
