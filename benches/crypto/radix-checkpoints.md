# Focused checkpoint reconstruction comparison

This standalone runner compares the fast base proof with deterministic affine
Horner checkpoints. It uses b16/t128, query W6 and update W7 by default, with three samples
per proof kind. `--digit-bits 8` through `--digit-bits 32` select the unsigned
radix width; `--challenge-bits 128|160` selects the challenge width.
`--population distinct|ten-shared|ten-groups` and
`--corpus FILE` use the [same explicit corpus contracts](radix.md). Every query
receives all 105 records, independently checks them and selects the exact 100;
every update receives all 100 original records, coordinate hints and proof.
`--transport records` uses the full record DTOs by default. `--transport packed`
uses the packed endpoint pair and the exact same field bytes in record order.

```sh
node benches/crypto/radix-checkpoints.mjs \
  --artifact /absolute/candidate-artifact --out /absolute/new-checkpoint-results \
  --pocket-ic /absolute/qualified-pocket-ic --population ten-shared \
  --corpus /absolute/host-corpora/ten-shared/generated-corpus.json --samples 3 \
  --digit-bits 20 --challenge-bits 128 --query-window 6 --update-window 7
```

The candidate must expose `fresh_schnorr_radix_fast_query` and
`fresh_schnorr_radix_fast_verify` and admit the selected parameters. With
`m=ceil(256/b)`, mode 1 produces `64*m+ceil(m/8)` base bytes. Mode 2 appends
`64*(m-2)+ceil((m-2)/8)` checkpoint bytes. The defaults give a 1,026-byte base
and 1,924-byte complete proof; b20 gives 13 columns, an 834-byte base and a
706-byte suffix for 1,540 bytes total. The prefix still
commits to the same original 201-term equation. The fast update independently
checks all checkpoint recurrences and its grouped base relation.

The packed candidate exposes `fresh_schnorr_radix_packed_query` and
`fresh_schnorr_radix_packed_verify`. Each fixed 192-byte record contains
`publicX[32] || message[32] || signature[64] || publicY[32] || nonceY[32]`.
Both public coordinate hints are required. Queries carry exactly 20,160 record
bytes and updates 19,200; their proof and scalar arguments remain separate.
The host retains raw packed reply buffers and complete wire files. It decodes
an independent record view after capture to compare every accepted field with
the selected population. Packed and record transports use the same independent
original201-term oracle, complete checkpoint bytes and adversarial updates.

`--query-window 2` through `--query-window 8` and `--update-window 2` through
`--update-window 8` select execution windows independently. Both proofs are independent of the execution window;
request arguments, scratch expectations and result metadata retain the chosen
window explicitly.

Before starting PocketIC, the existing independent host oracle recomputes all
base columns with Noble/OpenSSL. A separate Noble recurrence computes
`H(m-1)=W(m-1)`, then `Hj=2^b*H(j+1)+Wj` for j=m-2 down through j=1. The appended encoding is
H1 through H(m-2) in ascending order, using full XY slots and an LSB identity
bitmap. BigInt shifts extract each unsigned digit exactly, including the partial
top column for widths that do not divide 256. Every actual base prefix and complete checkpoint proof must match
the independent bytes. Unused identity bits and nonzero identity slots reject.

One traced noop precedes trials and is excluded from sample statistics. Base and
checkpoint call order alternates by sample. Unique 29-byte synthetic query
callers prevent query-cache hits; each query requires one actual completed native
trace with the exact module hash and query disposition. Updates use the existing
complete execution/DTS accounting. Wire bytes, raw traces, phase/body/page
counters, module/server/host/oracle receipts and owned-session closure are kept.
Whole costs include preparation, encoding/decoding, cleanup and actual page fees;
no overlapping counters are subtracted. Host elapsed times are local diagnostics.
The canister retains no preparation, validated inputs, proof or verdict cache.

After the sampled pairs, a fresh second installation receives only an excluded
noop and one direct checkpoint update. The records and complete selected-width proof
come from the independent host population/oracle. Its request must be byte-identical
to the latest query-backed checkpoint update. `offchain-direct-update.json` retains
the zero-query call history, inspections, packet hash and complete instruction
comparison. Session teardown closes both canisters.

Adversarial updates replace a checkpoint with a different curve-valid point,
alter identity/unused flags, reorder records, change a message, insert a
well-formed invalid equation and truncate the checkpoint suffix. All must reject.
Host-only tests need no build or server:

```sh
node --test benches/crypto/radix-checkpoints.test.mjs benches/crypto/radix-packed.test.mjs
```
