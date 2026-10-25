# Cold fixed-object read fusion

Baseline: `1f0076f4e40a2863da31446490a54646f12af445`, complete run
`2026-10-17-022339`. Candidate source is isolated under `source/`; no canonical
source, build or measurement was changed by its author. Independent review passed
for the exact source and tests below; native execution and measurement are pending.

## Shared access path

A benchmark metadata-only `len` call enters the SDK's already cached Store, then
`Actor::read` admits the current catalog descriptor and checks its revision against
the startup proof. The unchanged catalog payload is not reloaded. This admission
is outside the benchmark's inner counter.

Inside that counter, the generated `self.memory.data()?` getter admits the child
`ModuleRef` object, admits its public payload allocation, and reads the 32-byte
collection handle. The collection then admits its own descriptor and returns its
saved length. It reads no collection header, radix node, tree page or value.
Root-level module getters have additional catalog work; benchmark child module
getters go directly through `ModuleRef` to `Object`.

The accepted bounded-block API fuses cold stable allocation headers with their
payloads. Fixed Object projection instead uses a distinct allocation-header read,
then a separate field read. That overlap is a concrete opportunity shared by all
collection fields and ordinary fixed persistent records.

## Candidate

Immutable `Read::read_object` combines cold stable fixed-object admission and its
requested field read. It reads only the allocation header plus the prefix ending
at the requested field, capped at 3,968 payload bytes. It does not copy the whole
object or reserved allocation. Wider prefixes fall back to ordinary narrow reads.
Retained backing and already admitted blocks keep the existing narrow path.
`Write` is unchanged in this first experiment.

All current authority checks remain: the descriptor establishes resource identity,
owner, liveness, schema, size and placement; the live bitmap and allocation header
establish live allocation, incarnation, exact owner, ordinary payload kind and
capacity. Capacity may exceed the compiled object size, as before. The callback
receives only its checked requested field. Read-ahead bytes remain private, and
the backing's initialized-memory guarantee covers them.

This adds no cache, persistent field, application API or lifetime requirement.
Existing scope-local block and object admissions are populated after successful
fusion. Their `RefCell` borrows do not span the callback. Scratch ownership follows
the existing nested-read protocol: take its vector locally, lend it, and return
capacity afterward. Nested callbacks can borrow other payloads independently.

## Evidence and limits

Source patch SHA-256:
`03acbaa0b6c5b94843dcd58c69e915876c716f2783c5aee3a638fa9f74b065e0`.
`source-baseline.json` records before/after source hashes.

The measured stable-versus-retained metadata-only delta motivates this candidate;
its exact current charged address has not yet been established. IC source and
prior qualified probes explain why overlapping reads can trigger a tracking-region
mapping cost, but fusion can move that charge to a later read rather than remove
it. Only the whole call's newly built ordinary Wasm measurements establish the
benefit. Single fields far into a record copy extra prefix bytes, so small fields,
far-field fallback, warm repeated accesses and retained controls must be measured.

The approximately 85,000-instruction body-minus-inner floor includes current root
admission and its first retained metadata-region access. Removing that first read
alone could merely move the same charge to the collection descriptor, whose current
length must still be fetched. This experiment does not hide work before counters
or assume all of that floor is redundant CPU work.

## Qualification inputs

Tests patch SHA-256:
`2c23927c5dc60f77ba2fc04a399c5d01955941fbc5106eaf9f2a90fbb8ca48e3`.
It adds `object_preflight.rs` with six tests covering cold and warm Read/Write
controls on both placements, allocation capacity greater and smaller than layout,
nonzero field offsets, distant-prefix fallback, invalid identity/schema/owner/kind
and range, nested scratch callbacks, mutation, relocation and reopen. The native
trace records actual backend call ranges through the fixed-object Store author
API; its offsets are fixture-specific. It is not a full SDK/Actor/child binding
trace and does not model IC instruction fees. The ordinary benchmark matrix
exercises that complete application path.

Run from the pinned `ver1` environment:

```sh
cargo test -p cdk-rsx-store --test object_preflight -- --nocapture
```

The measurement owner applies the frozen source and tests at its controlled
checkpoint, runs existing object/access/binding tests, and compares newly built
ordinary benchmark Wasms with `022339`. Source formatting and both-patch
applicability passed; the candidate author has not run Cargo or PocketIC.
