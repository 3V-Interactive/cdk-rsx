# Bottom-up search with kind-sized Map allocations

Isolated combination on `3e3215de`: bottom-up one-search insertion and encoded
removal from `5a9cee40`, with kind-sized leaves and the general allocation-prefix
API from `24055b00`. Arena/prefix behavior and default wrapper observation are
unchanged from the latter. Every Map read, including insertion_path, validates
the actual prefix and declared leaf/branch extent before decoding rows.
All provider loans end before structural writes.

The bottom-up transient overflow workspace and t/t−1 split policy stay intact;
capacity and persisted codec stay fixed. For u64 pairs, leaves reserve 504
payload bytes and branches 1,016. Old exact-allocation/image fixtures are not
correctness oracles for this intentional allocation change.

Fresh native evidence belongs in
`rrt/tmp/hylix-round4-20261021/bottomup-leaf-map/`: full locked/offline metadata,
CLI/shared-harness preflight, codec/capacity and mixed models, owning keys and
values, read-pin/default-wrapper boundaries, short descendant rejection before
decode/write and trap/whole-image rollback after insertion/removal writes.
Runtime policies bind both changed source files. Fresh SDK checks passed 246
(45 docs), and RRts passed 139 (five docs), with no failures or ignored checks.
All guarded hashes matched; full three-workspace metadata, all three CLIs and 85 shared-harness
relative imports passed. Independent source review cleared the composition.
No canonical build, actual IC lifecycle or workload measurement runs in this lane. Component measurements
do not establish additive performance for this combination.
