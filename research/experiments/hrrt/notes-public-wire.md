# Bounded public IC Wire

Ordinary update/query methods, constructors and application inter-canister calls
now use bounded positional IC Wire. Parameter tuples and declared return values
are the contracts; method names select the schema. Public DTOs derive Serialize,
Deserialize and WireType. Native metadata generation emits `.wire.json`, and the
artifact tool validates that metadata against final Wasm exports. No Candid
application reader, descriptor, discovery method or fallback remains.

HRRT keeps ordinary heap ownership, its optional codec allocation locality and
plain Wasm startup. This change adds no Store or upgrade support. Wire owns
arbitrary integer magnitudes; domain checks still reject oversized workflow IDs,
configuration values and ledger amounts according to their existing bounds.
Existing benchmark reports identify their frozen older public codec; they do
not qualify this source conversion. Final native and actual-IC checks are a
separate batch.
