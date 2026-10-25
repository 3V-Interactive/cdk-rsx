# Rechain archive canister

Build this crate through the canonical RSX final-artifact builder, then provide
its transformed Wasm as immutable `cdk_rsx_rechain::ic::ArchiveConfig::wasm` in the
ledger application's build/startup configuration. The library does not hardcode
this repository path and never stores executable bytes in a memory contract.

The archive has one root attachment, its owner-authenticated Archive module.
`append_blocks` checks the fixed ledger owner, parent links and exact retries for
the complete batch before storing a prefix. Payloads remain opaque exact Wire
bytes; canonical action validation belongs to a typed Reader. `get_blocks` uses arbitrary Wire Nat
counter DTOs and immutable block payloads. KEEP lifecycle is generated from the
root contract. Initialization receives a bounded Wire-framed `ArchiveInit`; KEEP
receives a Wire-framed unit under a distinct method identity. Root decoder hooks
validate these private protocols before Store initialization or reopening, with
pre-copy limits of 1,024 and 64 bytes. Relative decoder paths resolve in the root
module, and native builds check their result types. Only the controlling ledger
creates/provisions or upgrades the canister. Outer management calls retain their
required Candid interface; no Candid unit stub, format fallback or old queue
conversion is used by this owned archive protocol. Actual PocketIC qualification is tracked by the
RRT harness, separately from native library state-machine tests.

The archive also exposes `get_transaction`, per-chain or fleet-wide
`total_transactions`, remaining record capacity, cycle balance and cycle deposits.
These report actual RSX storage policy; they do not emulate Motoko Region page
statistics. The ledger library owns funding and upgrade coordination.

The upgrade-hook continuation passes seven focused macro tests, native archive
compilation and a wasm64 check using the pinned builder's standard-library and
panic-abort flags. These are source/compile checks, not an actual IC KEEP run.
The earlier measured Wire heavy artifact predates this archive-only continuation.
