# Grouped API builds

The API builder now invokes Cargo once per placement, selecting all requested
canister packages together: two Wasm Cargo invocations for the default matrix
instead of 26. Independent packages can compile concurrently, and Cargo resolves
their shared dependencies once per batch. Stable features are package-qualified;
they do not change shared SDK features. Final artifacts and dep-info are captured
before the next placement can replace unsuffixed Cargo outputs.

The same source checkout at `f1a1804f` was rebuilt with only the builder changed,
using the pinned compiler, both content-freshness settings and 16 build workers.
All **26 prepared Wasms, 26 Candid interfaces, inspection/memory records and
compiler dep-info files were byte-identical** to the earlier canonical API
control. The compiler-input audit verified 225 local inputs against a 604-input
source/config manifest. Original artifacts, builder and checkout status were
restored after comparison; no performance measurements were rerun or rewritten.

The grouped build took **2.957 seconds with warm cached artifacts**. This is a
single warm-path observation, not a matched compilation speedup measurement.
The benefit established here is fewer Cargo invocations and parallel scheduling
without changing the produced canisters. Keep one build owner per physical
target; measurement workers can still run independently.

[Receipt](grouped-api-build/receipt.json), [before hashes](grouped-api-build/before.json),
[after hashes](grouped-api-build/after.json),
[build log](grouped-api-build/build.log), and
[compiler-input audit](grouped-api-build/compiler-input-audit.json) preserve the
qualification. The source manifest includes the changed builder's exact hash.
