# Round 4 independent factual signoff

The recorded evidence supports root's balanced selection of `b4cc74d1` / SDK
`d0e53afc`: clock reuse, safe LZ4 and one receive workspace. The independently
verified raw ledgers are [control](control-raw-audit.json),
[clock](clock-raw-audit.json), [metadata](metadata-raw-audit.json),
[safe LZ4](compression-raw-audit.json),
[clock plus LZ4](combined-envelope-raw-audit.json) and
[workspace](workspace-raw-audit.json). Each verifies 1,648 indexed shards,
44,252 execution rows, all archived source bytes and 24 artifact outputs, with
zero residual and no unknown callback role.

Against the fresh control, the selected image uses **81,295,083,464 I
(-0.544824%) and 327,750,805,928 cycles (-4.520156%)**. Charged peer request bytes
fall 62.5901% to 8,741,623. Exact work, calls, reply bytes, configurations,
latency populations and metrics, 29,400 ms simulated completion and grown
capacity (269,484,032 heap bytes; zero stable bytes) match. Installed/raw Wasm
is 3,674,175/3,563,154 bytes; installed growth is 0.389572%. Full values and
checks are in the [table](result-table.md) and [selection input](selection-input.json).

The tradeoff remains explicit. Page I is still **388,800,000 above control**;
the non-page remainder falls 834,141,468 I. Clock alone uses 293,385,852 fewer
instructions than the selected combination, while the combination saves
14,038,748,296 more cycles than clock alone. It is not the lowest-instruction
variant. Workspace's improvement over clock plus safe LZ4 is modest:
1,376,947 I and 2,753,894 cycles. Captures contain no per-name API totals, and
page addresses do not identify individual allocator objects.

[Independent actual IC verification](final-qualification-review.json) passes
all **5 lifecycle and 15 callback checks**, including recorded callback trap
counts 1/1/2. It rehashes 2,312 source records, all before/after guards, generated
host runtime and fixtures, and both images' outputs/source archives. Lifecycle
uses selected Heavy image `494ffe07483c4ad1d8103a264f6c63ea18dde47390ba7a504e0d496938a54d9b`;
callback uses distinct image `5e61e0d2afa59f34285966c7d56f207aa4d19d5a0fd8524dab3b606ce1d7c5b8`.
The selected [source/native review](compression-workspace-source-review.json)
also passes, with safe producer/dependency flags preserved and 250 recorded
native checks.

[Compiler-class evidence](compiler-class-review.json) records the automatic
LZ4 registry-closure change: control class `e30c0731` becomes selected class
`4339d64d`, despite unchanged SDK source. Selected Heavy and callback images
share the latter class; every policy identity remains raw and all alias lists
are empty. Qualification covers fresh installations and current-image drained
KEEP within that selected class. It establishes no old-control or old-envelope
cross-upgrade compatibility. The measured artifact/source identities remain
frozen when the verified implementation and evidence are committed.

No factual blocker remains in this recorded scope.
