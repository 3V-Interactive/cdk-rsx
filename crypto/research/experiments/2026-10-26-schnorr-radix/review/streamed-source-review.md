# Streamed four-column producer: source review passes

26 October 2026. Read-only source review; no native/Wasm build or server run by
this reviewer for this change. Runtime correctness and cost qualification remain
with the root build/measurement owner.

The new low-level API admits b8/16/32 and W2..8. It derives each exact byte-aligned
radix digit from the original canonical scalar, then reserves
`ceil((b+2)/W)` signed windows. Each stored digit fits one byte. The packed offset
`group*(4*N)+4*i+lane` has no collisions and fits precisely
`ceil(4*N*groups/33)` encoding slots. N is the original MSM term count here.
Independent integer checks pass 154,056 digit/reconstruction cases and 638,064
nonoverlapping packed offsets across supported b and every W2..8.

Original affine bases occupy N slots; four bucket banks preserve four independent
column outputs. Active destination indices have distinct residues modulo four,
so every gather/scatter update sees exact current bucket state. Inactive packed
lanes and old unoccupied buckets are never read. Unit-Z eligibility is set only
by first assignment, cleared before every subsequent update, and independently
checked by the existing fallback kernel. New broadcast helpers call the existing
checked mixed-add leaves; existing arithmetic kernels and defaults are unchanged.

Frozen tests cover exact minimum scratch, each buffer one element short, stale
0xff backing, partial lanes, changed term strides, identity/cancellation, maximal
digits/carry, all 16 active masks times all 16 sign masks and unit-Z fallback.
The protocol wrapper retains common preparation's N+m requirement and takes the
maximum with packed encoding capacity. It produces the same canonical proof;
statement preparation, Fiat–Shamir, validation and verifier are unchanged.

Host query/update windows are independent execution choices. Labels, archived
parameters and DTO validation retain both. Selected producer candidates must
match observed b/t/query-window values; the update receives its own selected
window. Execution windows remain excluded from the cryptographic transcript.

Reviewed SHA256s:

- `simd_msm.rs`: `69ca6b7bc244332237b452bd73936282f950490fdf26ae0818f469c6f7ed98e9`
- `msm_points.rs`: `6d83025e1752a77014729cc846114eb64134570984cf4c4e543abc1a77b23093`
- `radix_certificate.rs`: `48e2e2d85b4e2d67ecce19df1b4741be481662eba6d059f7cfa45d31084e41f9`
- Protocol tests: `eb5eee2efa430729cce4146f45f5b4e3dfff0ee67ae040d64a221d60009eff0b`
- Canister fixture: `b1c03ed2120f4e9355418dac423591754561a1e2a36ff5489523f54168a5a265`
- Host runner: `5ba6ff856b456932c46c30522e070d2370e5f8591cfc412808015dece4160f0f`
- Host vectors: `76232bfd2102f8a508ac8fa9c24eb98411907b4735a7ed452331dc8a640b1fcd`
