# Contract hashing and downstream const evaluation

The native-retained Fourcans app exposed a build-time scalability problem in the
complete persistent graph signature. Its seven typed workflow memories compose
many repeated native Cells, maps, enum slots and request/state records. The
compiler reached its `long_running_const_eval` threshold while instantiating
`ModuleRef<R>::CONTRACT`. This is a compilation limit, not measured canister
instructions, a failing memory contract or evidence that validation should move
onto normal canister calls.

The experiment uses the repository's pinned `nightly-2026-10-15`, two independent
Rust crates and no SDK modifications. The library contains a generic associated
constant evaluating a bounded 1,100,000-iteration loop; another associated
constant forwards it. The application instantiates that type and prints the
result. Each rejected application compilation took about two seconds. Source and
machine-readable results are in ignored `rrt/tmp/consteval-repro/`.

| Attribute placement | Downstream compilation |
| --- | --- |
| `allow` on the expensive library associated constant | Rejected |
| `allow` on both library associated constants | Rejected |
| `allow` on the whole library impl | Rejected |
| `allow` on the library crate | Rejected |
| `allow` on the application's forwarding constant | Rejected |
| Allowed non-generic library constant, forwarded by the generic constant | Rejected; downstream evaluates the non-generic constant again |
| `allow` on the application's crate | Passed |
| `rustc -A long_running_const_eval` for the application | Passed |

The diagnostic still points at the library constant carrying the narrow allow.
For this pinned compiler and cross-crate instantiation, additional narrow
attributes therefore do not unblock the app. A broad application suppression
would allow the work to finish but would retain the compile cost and make every
application responsible for it. The chosen direction is to reduce repeated graph
work while keeping the complete signature and exact recursive graph semantics.
In particular, memoized acyclic subgraphs should not need repeated descendant
scans solely to prove they do not touch active ancestors. Any change must compare
its output with uncached traversal, including mutually recursive graphs and both
value/object projections.

The implemented fix combines the compiled child contracts for the unanchored
`ModuleRef` and `Versioned` wrapper nodes, after bounded graph validation. It
does not replace the complete contract with a shallow fingerprint. Graph caching
also avoids redundant ancestry scans for known acyclic subgraphs. A separate
native graph anchor domain prevents a type's different `Codec` and `Retained`
graphs from colliding in the traversal cache. Exact hash-equivalence tests cover
self/mutual recursion, and the Store's 93 unit tests pass with these changes.

The actual native-retained Fourcans root now compiles and all six host tests pass
in `rrt/tmp/native-fourcans-tests.log` (4m37s total build). Its concrete root
contract still emits allowed long-evaluation warnings: this resolves the hard
cross-crate compilation failure, not all build cost. The generator's 29 tests
pass independently. Canonical Wasm and measured IC behavior remain separate
qualification gates; these build-time changes do not establish runtime speed.

The subsequent release/native Candid descriptor build exposed another instance:
monomorphizing generic Takt `Memory<Progress, Error>::decode` evaluates its
`Persistent` schema under the downstream crate's default lint. Narrow allowances
on the foreign function, an inlined foreign function, or its downstream caller
also fail in a separate two-crate reproduction (`function-results.json`). The
six passing tests did not instantiate this release path.

To unblock the requested native throughput measurement, **only the Fourcans
benchmark crate** now allows `long_running_const_eval`. The bounded contract
hashing still runs at build time, as do graph limits, schema validation and all
other checks. No runtime branch, contract bytes, SDK flags or global lint policy
changes. The artifact's source receipt records this workaround explicitly;
`tmp/fourcans-native-retained-failed-consteval/` preserves the failed log and
source snapshot. A general solution for expensive foreign generic contract
evaluation remains an SDK authoring issue; this local allowance is not presented
as its resolution.

With that scoped allowance, the canonical descriptor and wasm64 builds finish,
artifact validation passes, and the 289-input source guard records no drift.
The resulting native Fourcans Wasm is 5,915,412 bytes. Its receipt is
`tmp/fourcans-native-retained/source-receipt.json`; actual IC tests and throughput
measurements are subsequent gates.
