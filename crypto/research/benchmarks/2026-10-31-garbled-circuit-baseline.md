# Portable garbled-circuit function costs

Generated from actual IC Wasm64 measurements. Instructions include page fees;
body, diagnostic harness subtraction and complete checked update are distinct.

- Suite: `c93cec6c2f3fd4e73d9928f5a2634786706b6691feddc055e990e1a6e00f0daf`.
- Source receipt commit: `b5a40b12f69e2acec90edf7c94fa9d1929716794`; exact dirty inputs are archived by the canonical builder.
- Artifact SHA-256: `56ab2178f86f24bac36cce0ad81d0b63dd1d576324552a2aec8321446d4db189`.
- Runtime: PocketIC normal13; actual prepared wasm64 typed-root.

| Function | Actual operations | Fill bytes | Raw body / operation | Harness-adjusted body / operation | Whole checked update / operation | Whole page fees / operation |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| xor | 1 | 0 | 417.0 | 137.0 | 332,548.0 | 320,000.0 |
| xor | 100 | 0 | 77.4 | 39.8 | 4,489.6 | 3,200.0 |
| xor | 1,000 | 0 | 154.3 | 119.1 | 1,552.6 | 400.0 |
| gf-double | 1 | 0 | 647.0 | 367.0 | 333,033.0 | 320,000.0 |
| gf-double | 100 | 0 | 307.4 | 269.8 | 4,715.6 | 3,200.0 |
| gf-double | 1,000 | 0 | 384.3 | 349.1 | 1,781.0 | 400.0 |
| aes-setup | 1 | 0 | 17,352.0 | 17,072.0 | 358,467.0 | 320,000.0 |
| aes-setup | 100 | 0 | 20,244.1 | 20,206.5 | 33,418.6 | 6,400.0 |
| aes-setup | 1,000 | 0 | 18,801.3 | 18,766.0 | 28,961.8 | 2,080.0 |
| aes-block | 1 | 0 | 7,979.0 | 7,699.0 | 340,471.0 | 320,000.0 |
| aes-block | 100 | 0 | 7,639.4 | 7,601.8 | 12,053.2 | 3,200.0 |
| aes-block | 1,000 | 0 | 7,716.3 | 7,681.1 | 9,114.8 | 400.0 |
| gate-hash | 1 | 0 | 8,755.0 | 8,475.0 | 341,141.0 | 320,000.0 |
| gate-hash | 100 | 0 | 8,415.4 | 8,377.8 | 12,823.0 | 3,200.0 |
| gate-hash | 1,000 | 0 | 8,492.3 | 8,457.1 | 9,889.3 | 400.0 |
| and-garble | 1 | 0 | 34,762.0 | 34,482.0 | 437,303.0 | 320,000.0 |
| and-garble | 100 | 0 | 34,426.4 | 34,388.8 | 109,082.0 | 3,200.0 |
| and-garble | 1,000 | 0 | 34,743.3 | 34,708.1 | 106,388.6 | 640.0 |
| and-evaluate | 1 | 0 | 17,438.0 | 17,158.0 | 349,901.0 | 320,000.0 |
| and-evaluate | 100 | 0 | 17,104.4 | 17,066.8 | 21,513.4 | 3,200.0 |
| and-evaluate | 1,000 | 0 | 17,261.3 | 17,226.1 | 18,660.1 | 480.0 |
| prg-fill | 1 | 16 | 2,767.0 | 2,487.0 | 335,637.0 | 320,000.0 |
| prg-fill | 1 | 128 | 4,927.0 | 4,647.0 | 342,264.0 | 320,000.0 |
| prg-fill | 1 | 1,024 | 36,301.0 | 36,021.0 | 408,847.0 | 320,000.0 |
| prg-fill | 1 | 65,536 | 2,455,229.0 | 2,454,949.0 | 5,407,765.0 | 560,000.0 |
| prg-fill | 1 | 1,048,576 | 39,276,989.0 | 39,276,709.0 | 81,522,219.0 | 4,160,000.0 |
| eq8-garble-gate-only | 1 | 0 | 275,935.0 | 275,655.0 | 735,577.0 | 320,000.0 |
| eq8-garble-gate-only | 10 | 0 | 275,624.5 | 275,563.4 | 436,692.4 | 32,000.0 |
| eq8-garble-gate-only | 100 | 0 | 278,793.4 | 278,755.8 | 410,072.5 | 6,400.0 |
| eq8-garble-gate-only | 1,000 | 0 | 277,910.3 | 277,875.1 | 406,178.1 | 2,640.0 |
| eq8-evaluate-gate-only | 1 | 0 | 121,679.0 | 121,399.0 | 457,866.0 | 320,000.0 |
| eq8-evaluate-gate-only | 10 | 0 | 121,377.5 | 121,316.4 | 159,418.5 | 32,000.0 |
| eq8-evaluate-gate-only | 100 | 0 | 122,947.4 | 122,909.7 | 132,812.7 | 6,400.0 |
| eq8-evaluate-gate-only | 1,000 | 0 | 122,624.3 | 122,589.1 | 129,157.5 | 2,880.0 |

All raw samples and controls remain in JSON/CSV. A whole garbling update also
evaluates/checks its outputs after the body counter; its total is not a pure
Alice execution cost. Equality rows are local gate-only fixtures, with fresh
garbling and selected labels supplied by the test harness. They do not include
OT, authenticated messaging, network rounds or an application protocol.

PRG fill uses a previously constructed reader. Cached AES/hash/AND rows exclude
AES schedule initialization; `aes-setup` measures that constructor separately.
Outputs and operands are staged outside microbench bodies. Equality garbling
includes fresh per-query BLAKE3 PRG construction. Measured body costs include
the typed loop, black-box barriers, output writes and page admissions.

The signed harness subtraction is diagnostic; it is not an authoritative
instruction-limit figure. Page fees are already included in whole updates.

Required wall-clock statistics and peak-live-heap values are null because they
were not measured. Page capacity and traced host durations are separate fields.

Full private-protocol IC rows remain explicitly BLOCKED. Portable OT reference
qualification uses Wasmtime fuel, a different meter, and is reported separately.
