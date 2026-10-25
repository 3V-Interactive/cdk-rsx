# Independent IC qualification review

Read-only audit passes. Independently verified all 35 execution input hashes,
all 386 identical before-build / after-build / after-run source entries, the
three current Wasm hashes and matching selected physical profiles, executed
runner source, and re-run codec suite's actual async artifact identities.

Recorded pointers/capacities and source assertions establish initialized
100→120-MiB ownership across real suspension and competing calls, forced moving
realloc with complete byte checks, query/trap rollback, reuse, changed-binary
KEEP, and explicit zeroing of 100 MiB overlapping previously dirty payload.
The 900-MiB allocation has two volatile endpoint accesses with checksum
`0xAB9E`; it does not claim initialized 900-MiB data. Current-profile raw markers
extend above 5 GiB and cover absolute/backend-relative 4-GiB boundaries sparsely.

The exact small archived image is rejected by the IC's minimum-memory check.
The exact old sparse image has sufficient capacity and reaches the incompatible
bootstrap trap before runtime reset; it has no old pre-upgrade hook. Both paths
preserve old executable/state/live heap/capacity and continued writes; sparse
markers also survive. Source ordering supplies the guard-before-reset proof,
which cannot be inferred merely from successful rollback.

Cleanup records explicit inactive checks for the two observed server PIDs.
No blocking safety, IC compatibility, provenance or claim-scope issue found.
This is correctness/capacity evidence; matched application performance and
native/build checks remain separate receipts.
