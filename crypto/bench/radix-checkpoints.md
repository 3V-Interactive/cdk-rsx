# Focused checkpoint reconstruction comparison

This standalone runner compares the fast base proof with deterministic affine
Horner checkpoints. It uses b16/t128, query W6 and update W7 by default, with three samples
per proof kind by default. `--population distinct|ten-shared|ten-groups` and
`--corpus FILE` use the [same explicit corpus contracts](radix.md). Every query
receives all 105 records, independently checks them and selects the exact 100;
every update receives all 100 original records, coordinate hints and proof.

```sh
node crypto/bench/radix-checkpoints.mjs \
  --artifact /absolute/candidate-artifact --out /absolute/new-checkpoint-results \
  --pocket-ic /absolute/qualified-pocket-ic --population ten-shared \
  --corpus /absolute/host-corpora/ten-shared/generated-corpus.json --samples 3 --update-window 7
```

The candidate must expose `fresh_schnorr_radix_fast_query` and
`fresh_schnorr_radix_fast_verify`. Query mode 1 produces the 1,026-byte base proof;
mode 2 appends 898 bytes for a 1,924-byte checkpoint proof. The prefix still
commits to the same original 201-term equation. The fast update independently
checks all checkpoint recurrences and its grouped base relation.

`--update-window 2` through `--update-window 8` select another update execution
window. Query W6 stays fixed. Both proofs are independent of the execution window;
request arguments, scratch expectations and result metadata retain the chosen
window explicitly.

Before starting PocketIC, the existing independent host oracle recomputes all
base columns with Noble/OpenSSL. A separate Noble recurrence computes
`H15=W15`, then `Hj=2^16*H(j+1)+Wj` for j14 through j1. The appended encoding is
H1 through H14 in ascending order: fourteen full XY slots plus two LSB identity
bitmap bytes. Every actual base prefix and complete checkpoint proof must match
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
noop and one direct checkpoint update. The records and complete 1,924-byte proof
come from the independent host population/oracle. Its request must be byte-identical
to the latest query-backed checkpoint update. `offchain-direct-update.json` retains
the zero-query call history, inspections, packet hash and complete instruction
comparison. Session teardown closes both canisters.

Adversarial updates replace a checkpoint with a different curve-valid point,
alter identity/unused flags, reorder records, change a message, insert a
well-formed invalid equation and truncate the checkpoint suffix. All must reject.
Host-only tests need no build or server:

```sh
node --test crypto/bench/radix-checkpoints.test.mjs
```
