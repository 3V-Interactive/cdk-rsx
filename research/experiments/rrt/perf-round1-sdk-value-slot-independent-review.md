# Independent review of tag-free native value slots

Reviewed the combined final SDK wrapper at `28d45999` (`7c484f57` followed by
`28d45999`), with accepted reference-proof prerequisite `789c8b2d`. No source
blocker was found. The review covers the final tag-free representation, not the
superseded intermediate layout. It made no production changes and ran no builds
or tests. The SDK and Takt lanes own the native and actual IC gates.

The SDK worktree contains an unaccepted cache ancestor. That ancestry is not a
dependency approval: import only the selected wrapper commits and accepted
prerequisite. This review does not qualify the cache experiment.

## Payload capacity and layout

The previous Native `Cell<T>` admits `size_of::<T::Slot>() <= MAX_ALLOCATION`.
`ValueSlot<T, INLINE>::NATIVE_VALIDATE` uses exactly that bound, including the
zero-sized case. A larger-than-inline slot delegates construction and reads to
the ordinary `Cell<T>` implementation. It subtracts no wrapper header or tag
from the old payload capacity. The SDK's focused test constructs and reads a
full 1,048,512-byte fallback through an enclosing Cell.

The private union contains `[u8; INLINE]` and `Cell<T>`. It contains no
`T::Slot` field or alignment marker. Its enclosing head therefore depends on
the configured inline capacity and ordinary Cell handle layout, rather than a
large payload's size/alignment. The supplied 524,288-byte-aligned payload case
retains a 384-byte wrapper and a 1,152-byte three-slot head. Ordinary containing
collection allocation and ownership limits still apply to the chosen head.

`is_inline` and every representation branch use only
`size_of::<T::Slot>() <= INLINE`. No mutable runtime discriminator can select
another union member. The slot is an immutable value; it has no separately
mutable resource identity when inline.

## Selected contracts and byte access

The wrapper ABI includes its size, alignment, configured capacity, selected
representation and selected child ABI. Both value/object ContractGraph edges
and the ReferenceGraph include only that representation: `T::Slot` inline, or
the complete typed `Cell<T>` graph in fallback. The fallback Cell still names
its payload descendants. Capacity and descendant changes therefore remain
contract changes; an inactive representation is not added to the persisted
contract. Native graph anchors retain the existing compiler-only identity rule.

Construction zeroes the inline array before the trusted native slot writer runs.
The wrapper's `Retained::write` first zeroes its complete target extent, then
copies only the initialized selected slot prefix or writes the Cell handle.
It never copies dormant union bytes or ordinary Rust payload padding. Reading
the inline payload uses the existing unaligned `Retained::read` contract;
fallback uses the Cell implementation. `validate_bytes` requires the exact
outer length and delegates to the selected inner representation, preserving
checks for invalid native bit patterns such as a non-boolean byte.

The alignment regression demonstrates that the wrapper imposes a weaker
alignment than the supplied inline payload type. The code review establishes
that native reads/writes use their explicit unaligned contract; it does not
infer a particular runtime pointer alignment from that assertion alone.

## Owning aliases and reclamation

`visit_references` reads only the selected typed slot and delegates its complete
visitor. Repeated child aliases remain repeated owning occurrences. Inline
copies preserve descendant resource identities; fallback copies retain the
same Cell identity. `same_references` delegates to the selected typed proof,
rather than comparing raw bytes, padding or heap addresses. The Cell proof
compares the complete ResourceId; the accepted general contract permits true
only for equal owning-identity multisets, including multiplicity.

The containing native collection still applies ReferenceChanges. Its ordinary
path coalesces multiplicities and attaches new edges before removing old edges.
The new constructor uses the existing retained placement and fatal mutation
scope, and its documentation requires publication through a tracked mutation
in the same Write. It introduces no independent owner, raw Store capability,
ordinary-heap persistence graph or disposal mechanism. Scoped Binding exposes
only `get`; lifting uses the caller's existing read admission. A transient copy
does not itself pin a resource or acquire its containing module's authority.

The existing per-command `finalize_disposals` examines touched resources and
defers descendant work. `reclaim_units` continues to spend one explicit budget
turn on an edge, allocation fragment or descriptor. The wrapper adds no eager
descendant walk or unbounded reclamation loop. Detach/reattach and last-alias
lifetime therefore stay on the same Store machinery, with the selected visitor
providing its edges. This is a source conclusion, not a new IC KEEP or callback
cleanup pass claim.

## Evidence and final source check

The SDK lane's [receipt](../../ver1/research/native-value-slot-evidence/receipt.json)
records nine focused tests and a full Store/Collections gate of 869 passed,
zero failed across 122 groups. Its reported wall time is 193.974 seconds:
169.863 seconds before the initial Cargo compilation marker and 24.111 seconds
for tests plus doctest compilation. These are native gate timings, not IC
performance results. The tests cover threshold/fallback behavior, the full old
payload bound, alias multiplicity, owner denial, detached snapshots,
detach/reattach, reopen, invalid bytes, padding and large alignment.

At the final check, worktree HEAD was `ffcb4b84`, clean. That commit adds only
research/evidence; the reviewed source and tests match `28d45999` and the SDK
receipt exactly:

| File under `ver1/crates/cdk-rsx-store/` | SHA-256 |
|---|---|
| `src/retained.rs` | `695240bff9a39af386f4083aa90f9e298a2904aa2859e06a1b3ebe4acfc94b65` |
| `src/retained/inline.rs` | `193b69223bb5c7219da80d48d47f56a4c483d0b274ae21d5b75f67ff5dba9f53` |
| `tests/inline_values.rs` | `dd4833944d2b57b0637d016049d56e18044200a4560d499d1da8f084d1ea3783` |

Takt adaptation, actual IC lifetime/rollback qualification and matched complete
workload performance remain separate gates. Removing small payload resources
can reduce reads and ownership work, but the generic heavy-profile percentages
do not predict this candidate's gain or establish a 2x result.
