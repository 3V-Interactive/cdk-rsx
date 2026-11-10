# Initial 100-signature measurements

Actual wasm64 PocketIC executions, 100 valid records per update and three
samples. These stage **raw input bytes** in a separate setup call; the named
fresh algorithms parse and validate each public key inside the measured call.
They do not reuse validated public-key tables from an earlier call. Complete
endpoint counts include the fixture driver, but omit transporting the original
keys/signatures/hints in the compact run request. Full uncached Wire ingress
qualification remains separate.

| ECDSA, 100 distinct signers | Whole endpoint instructions | Per signature |
|---|---:|---:|
| Ordinary, fresh SEC1 | 228,433,710 | 2,284,337 |
| Checked inverse hint, fresh SEC1 | 210,886,073 | 2,108,861 |

First two samples agree exactly; sample three adds 162 instructions to both.
Hints reduce the complete staged endpoint by 7.68%. Corresponding body counts
are 227,976,184 and 210,348,804; page charges are 560,000 and 640,000. Page fees
are already included, not added to these totals.

| BIP340, 100 distinct signers | Whole endpoint instructions | Per signature |
|---|---:|---:|
| Individual, fresh validation | 229,534,706 | 2,295,347 |
| Pippenger window 4 | 198,027,483 | 1,980,275 |
| Pippenger window 5 | 190,265,043 | 1,902,650 |
| Pippenger window 6 | 197,377,619 | 1,973,776 |
| Pippenger window 7 | 228,563,700 | 2,285,637 |
| Binary Straus | 323,950,362 | 3,239,504 |

Window 5 saves 17.11% against fresh individual verification. Its body count is
189,767,323; page charges are 800,000 (0.42% of the complete endpoint). All three
samples agree exactly. One signer with 100 distinct messages is a separate
population: window 5 costs 190,144,703 versus 229,562,696 individually.

Reproduce with [the runner](../../../benches/crypto/README.md). Local immutable evidence is
under `crypto/bench/results/ecdsa-fresh-staged100-20261025`,
`bip340-first100-20261025` and `bip340-onekey100-20261025`; raw artifacts/results
are intentionally ignored. The small source-pinned summary beside this report
records their artifact identity. These are experimental implementations, not an
independent cryptographic audit.
