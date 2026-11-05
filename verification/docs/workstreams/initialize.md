# Initialization proof

Initial checkpoint: factory baseline `9d6587bf886e6223ada0abcfae68b2a9546f9336`, SDK
`757bf506bb84c6487d6b367d56bb7f7bed96aea3`. Product source is unchanged. This
work uses the independently qualified Creusot frontend from factory commit
`441a0cf6`, with strict source-erasure checking on the native 64-bit proof target.

## Checked behavior

`initialize_proof` checks the entire production `Pool::initialize` body, including
the original configuration checks, `is_none_or` closure, optional growth,
metadata memset, saved-header writes, free-summary loop and both permanent run
marks. The function itself and its formatting helpers are not trusted.

On successful return the contract establishes:

- Exact protected-run metadata and every saved header field, including the
  physical count/complement, installation flag/complement, capacity, format end,
  reserved count and alignment origin.
- Enough physical pages for both the reserved prefix and optional protected run,
  bounded by the configured maximum.
- The exact Control/free ownership map and exact run heads/ends across the full
  packed table, plus the concrete partition invariant and both boundary and free
  summary invariants.
- Preservation of the existing Store-root words below `ROOT_BYTES`.

Invalid arguments return `Invalid` without changing the resource's page count or
control words. `Exhausted` requires a valid request that originally needed growth;
`Corrupt` requires a valid configuration and an excessive resulting page count.
All returned errors preserve control words under the pinned provider contract.
At that original checkpoint the weaker primitive allowed a failed request to
grow memory, so the theorem exported count monotonicity rather than a general
error-count frame. Current SDK growth is exact and failure-atomic; the original
initializer postcondition remains a weaker contract. Unchanged count when no
growth is required is explicit.

The checked positive client `initialize_without_growth` proves that a valid
request with sufficient existing pages returns `Ok`. This is conditional on the
same unique provider resource, rather than a fabricated sequence. These are
partial-correctness guarantees on return; the inherited ownership-update
termination obligation remains documented in the main composition scope.

## Provider boundary

The resource description in this original checkpoint is historical. The fifth
batch [resource interface](resources.md) replaces the full-page u64 permission
with metadata-only bytes and a checked fixed native owner/root-loan composition.
Its primitive, growth and target limits remain explicit.

`provider.rs` gives initialization and validation one shared physical resource.
Private, non-Copy `PhysicalState` holds a unique mutable borrow of the actual
`Perm<*const [u64]>` plus a private page count. There is no safe constructor or
page-count setter. Both permission accessors are checked ghost code. Pool identity
is defined from opaque backing identity, so constructing a pool needs no axiom
about an already valid header, partition or summary.

`physical_ready` assumes that the caller already owns the full live, pinned
control page before any growth: 8,192 actual `u64` words. That allocation must stay
live through the call and disjoint from the pool object and its `Config` fields.
Only a config-field frame is added to the checked table mutators; no equality over
the entire generic backing is assumed.

Alongside the raw `read_proof`/`write_proof` bridges, initialization uses five
explicit provider primitives:

- `observed_pages` maps to `Backing::pages`, independently of saved-header values.
- `grow_pages` maps to `Backing::grow_to`, preserves the pinned control allocation,
  identity and existing words, never decreases the count, and promises the requested
  count on success in the original model. The current primitive instead requires
  exact success count and unchanged failure count; see [claim](claim.md).
- `observed_control_ptr` maps to `Backing::control_ptr` and identifies the exact
  allocation held by the permission.
- `control_add` maps to raw pointer `add`, with the actual permission's pointer,
  provenance and bounded control-page offset.
- `zero_metadata` maps to the production `ptr::write_bytes::<u8>` call and promises
  only the exact constant-range word effect and frame, without format invariants.

Resource provisioning and these physical contracts are still a provider proof
obligation. This does not prove initialization from empty physical memory,
relocating native-backing permission transport, payload zeroing outside metadata,
or every unsafe `Backing` implementation.

The pinned std metadata exposes no erasure body for `Option::is_none_or`, and its
Creusot contract is missing. A narrow, explicit stdlib TCB declaration mirrors
`is_some_and`: `None` returns true and resolves the callback; `Some(t)` requires
its precondition and satisfies its once postcondition. Its std body is not claimed
as checked. The runner audits that exact declaration and the raw primitive bodies.

## Validation

`python3 verification/tools/creusot.py run` checks strict source erasure, rejects
missing or open reports, and exercises both designated negative controls. The
local scope contains 58 files: the previous 52, two checked provider accessors,
and initialization, its two pure formatting lemmas and its successful client.
Final local result: all 58 files / 208 goals / 921 prover leaves closed with
strict source erasure, and both designated negative controls passed. One unchanged
baseline `first_occupied` query initially missed its solver budget under 32 workers;
replaying that same staged VC with four workers and a 15-second median closed it.
Every recorded input hash was checked unchanged before and after that replay, and
the full report directory was validated again. No contract was weakened.

All 67 tooling unit tests, documentation links and research indexes passed.
Generated translations, solver reports and logs remain ignored and uncommitted.

The integration audit made the intended nonempty physical prefix explicit:
`physical_ready` now requires at least one provider-exposed page. A live initialized
capacity buffer alone does not imply that the provider already exposes page zero.
At count zero, conforming growth may zero that newly exposed page and therefore
cannot promise arbitrary prior control-word preservation. The stronger admission
fixes that proof-boundary gap without a production change. It leaves runtime
initialization from an empty image supported but its permission provisioning
unproved, as stated above. Validation may still observe zero pages and reject;
this is not a global invariant on every PhysicalState value.
