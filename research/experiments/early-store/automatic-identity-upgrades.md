# Automatic identity across canister upgrades

The central distinction is discovery versus allocation. A host must discover
its durable module after upgrade; a nested map does not need an externally
assigned name because its handle already lives in that module's stored graph.
Current application lifecycle and ownership rules are in
[convention.md](../../convention.md); this note explains their identity model.

## Implemented contract

The current design separates structural encoding, memory revision and discovery.
This section supersedes the earlier family-derived catalog design; see
[structural schemas and memory revisions](structural-schemas.md) for its rationale.

Plain `Persistent` derives a structural codec. Field and variant IDs are generated
from their names and collision-checked during compilation; there are no manual
numeric tags or per-type family/version attributes. The complete memory boundary
also derives `MemoryContract` in its `memory/vN.rs`, inferring N at build
time. Revisions are checked on root attachment, separately from codec shape.
Rust type names, paths and revisions do not enter structural fingerprints.
Reordering fields preserves representation; renaming them changes it.

`Module::create` / `open` select one fixed default attachment per kernel. Explicit
additional root labels share a kernel-wide namespace independent of their types.
The catalog uses a framed label hash for lookup and saves the exact label for
comparison. A collision returns an error; V1 does not silently alias state or
implement a hash-collision chain. Child instances need no labels or registration.

Installation creates a catalog/root once. `Module::open` checks its memory revision,
structural schema and compiled object contract, then loads its saved root without
running the initializer.
Adding child memory stores newly allocated handles without renumbering old ones.
An absent attachment or incompatible contract is an error, not a reason to format
the kernel again.

Every public resource handle has a persisted 128-bit kernel namespace, reusable
descriptor slot and nonreused serial. Reopen loads the namespace unchanged;
native formatting obtains a fresh namespace from OS entropy. IC adapters supply
one canister-local hybrid domain and verify both backing anchors on reopen. Their
constants are part of the backend format. They are not globally unique object
addresses across canisters.

Native snapshots copy the namespace too. Two independently writable copies are
not automatically rekeyed and must not be treated as independent identities.
Portable image import/rekeying is outside this prototype.

Resource checks reject foreign kernels; immutable descriptor caches use complete
`ResourceId` keys, so matching local slot/serial values cannot hit a foreign
entry. Cache misses validate namespace before resolving persisted descriptors.
Allocation groups carry their resource identity at runtime.
Internal local words can be stored compactly and reconstructed only within the
owning resource's context. Reclaimed descriptor slots and block addresses cannot
resurrect old committed handles because committed serials/incarnations are not
reused. Counters fail before overflow. IC execution rollback also restores
identity counters: identities from a failed execution must not escape its
authoritative host boundary. Store does not independently roll back native errors.

## Upgrade and migration boundary

Memory preservation, discovery and schema conversion are separate obligations.
Stable memory preserves bytes through the platform upgrade contract. Retained
Wasm memory uses the checked keep-memory startup profile; runtime bindings and
caches are reconstructed after the upgrade. Name discovery cannot compensate
for erasing the backing image.

Compatible code opens the existing root. A changed representation or meaning
uses an explicit conversion to a strictly greater memory revision. Source and
target structural fingerprints may match; the kernel also checks both revisions
and the conversion plan. The library can execute a bounded conversion atomically
or persist a resumable plan, cursor and target before atomic root activation.
The active generation invalidates old bindings.

The preferred model has one attached actor root. Its child modules compose
converters under the same write freeze and root publication. Deliberately separate
named roots retain independent catalogs and migration gates. Changing an explicit
attachment label changes discovery identity, while renaming a Rust type or moving
its file does not. An inline child's same-shape semantic revision does not alter
its parent codec, while `ModuleRef` incorporates that revision. The frozen
parent/root must advance explicitly and compose its conversion in either case.
Schema compatibility does not establish Takt/Reactor business compatibility or
safe handling of outstanding remote callbacks. Those remain host/library
responsibilities. The cdk-rsx SDK supplies an executor and async-call integration;
its generated pre-upgrade hook checks storage, callback and executor quiescence.
That check does not establish application-level business compatibility.

## Review findings and evidence

Review found two ways that seemingly local identities could be misapplied:
matching slot/serial values in two kernels, and matching local group addresses
when callers supplied a local resource with a foreign group. Public resource
qualification and runtime group qualification now reject these cases. Review
also required allocator control payloads to reject public writes and resource
root assignment.

Identity/module tests cover wrong kernels, warmed caches, both retention
endpoints, exact name collisions, duplicate creation, more than 255 named
instances, schema mismatch, reopen and named migration. The IC harness exchanges
retained/stable handles with matching local slot/serial values and checks
namespace rejection before and after real upgrades. See the final
[verification record](../docs/verification.md) for executed checks.

Implementation: [module catalog](../crates/cdk-rsx-store/src/module.rs),
[identity encoding](../crates/cdk-rsx-store/src/identity.rs),
[allocation groups](../crates/cdk-rsx-store/src/storage/placement.rs),
[IC fixture](../tests/ic/README.md).
