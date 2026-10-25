# Collection crate split qualification

Status: **pending**. This directory records a fresh native, compile-contract and
actual PocketIC qualification of the collections crate split. Earlier accepted
format-8 evidence remains immutable in the Store optimization artifact directory.

The intended boundary is a collection-independent `cdk-rsx-store`, built-in data
structures in `cdk-rsx-collections`, and a separately compiled example collection
that depends only on the Store. Ordinary data access retains static Rust dispatch;
the extraction does not introduce runtime plugin registration or an undo journal.

The qualification will execute:

- Workspace all features, Shop V1, Store without derive and Collections without
  derive, including all existing ownership, nested conversion, alias, reclamation,
  mixed-object and pool tests after their package ownership moves.
- Actual compilation of invalid and valid authoring contracts, scoped collection
  capabilities, query/write restrictions and Wasm64 authoring.
- Cargo dependency-graph policy proving that neither Store nor the SDK normally
  depends on the built-in collection crate, and that the external example uses
  the public Store extension boundary.
- Fresh builds and actual PocketIC installation/calls/upgrades of ten application
  binaries and three low-level memory-demo binaries, including mixed memory trap
  rollback, root conversion, DTS and asynchronous recovery.

`freeze.py capture` creates an immutable manifest and source archive after all
source owners freeze. It includes the common build manifest, new collection and
external example source, both native IC harnesses and their Cargo lockfiles.
`freeze.py verify` then rejects any source change during qualification. Build
scripts also compare source manifests before and after producing the exact Wasms.

Performance observations belong to the independent measurement cohort, not to
these correctness claims. Native execution counts overlap across configurations.
