# New collection IC qualification

This runner qualifies the four new collection canisters in retained and stable
placement using the real cdk-rsx lifecycle and PocketIC 16. Qualification probes
are feature gated in the collection's owning benchmark module. Ordinary
benchmark Wasms exclude them. Root modules only construct attachments and bind
services.

The campaign checks ordinary persistent values across a keep-memory upgrade,
fresh service binding, discarded query mutations, trap rollback, and successful
retry. Negative query probes deliberately use the existing trusted SDK Store
access, as the SDK growth qualification does; application queries retain their
immutable access boundary. The host compares exact stable images, capacities,
logical values and Store statistics before and after discarded work.

Additional collection-specific boundary probes execute in a single module
scope. Their temporary edge-case resources are disposed and are not an
upgrade-persistence claim; bounded physical reclamation may remain pending.
The ordinary attached collection is the state tested across upgrade. Bloom
results never report a made-up cardinality.

A separate small conversion canister has root and opaque child V1/V2 contracts.
Its V2 root upgrade composes the child conversion; public collection adapters
convert HashMap and RadixMap values by adding a field. Four saved Radix keys are
4096 bytes long, exercising an upgrade continuation larger than the previous
512-byte frame ceiling. The host installs V1, populates it, upgrades to the
different V2 Wasm, verifies every value and the new field, mutates it and performs
a further same-contract reopen. This is actual typed conversion coverage, unlike
the unchanged-contract upgrades of the ordinary four collection fixtures.

The measurement owner grants the build and execution window. `build.sh` produces
twelve Wasms using existing shared targets and the pinned compiler; `run.py`
starts ten independent cases, up to eight at a time, with owned-process cleanup.
Source and artifact digests are verified
before and after execution. Receipts go in the separate qualification artifact
directory; they are not ordinary performance samples.
