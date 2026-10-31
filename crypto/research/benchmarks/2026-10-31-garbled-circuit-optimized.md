# Portable garbled-circuit function costs

Generated from actual IC Wasm64 measurements. Instructions include page fees;
body, diagnostic harness subtraction and complete checked update are distinct.

- Suite: `c93cec6c2f3fd4e73d9928f5a2634786706b6691feddc055e990e1a6e00f0daf`.
- Source receipt commit: `b5a40b12f69e2acec90edf7c94fa9d1929716794`; exact dirty inputs are archived by the canonical builder.
- Artifact SHA-256: `d39a7c0bfcc86be1db9dd7f4535e35d6e7eff0582bf4b66c25baa8737d86fcdb`.
- Runtime: PocketIC normal13; actual prepared wasm64 typed-root.
- Variant: `prg-xof4+batched-aes`.

Matched scalar and optimized runs use the same inputs and complete work.
Both preserve raw counters and post-timer checks.

| Operation | Batch | Scalar body / operation | Optimized body / operation | Reduction |
| --- | ---: | ---: | ---: | ---: |
| and-garble | 1,000 | 34,743.3 | 11,347.3 | 67.3% |
| and-evaluate | 1,000 | 17,261.3 | 9,511.3 | 44.9% |
| prg-secret32 | 1,000 | 3,340.3 | 2,419.3 | 27.6% |
| prg-fill 65,536 B | 1 | 2,455,229.0 | 986,643.0 | 59.8% |
| prg-fill 1,048,576 B | 1 | 39,276,989.0 | 15,774,483.0 | 59.8% |
| eq8-garble-gate-only | 1,000 | 276,114.3 | 104,228.3 | 62.3% |
| eq8-evaluate-gate-only | 1,000 | 122,624.3 | 68,183.3 | 44.4% |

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
| and-garble | 1 | 0 | 11,366.0 | 11,086.0 | 382,832.0 | 320,000.0 |
| and-garble | 100 | 0 | 11,030.4 | 10,992.8 | 54,685.3 | 3,200.0 |
| and-garble | 1,000 | 0 | 11,347.3 | 11,312.1 | 51,992.6 | 640.0 |
| and-evaluate | 1 | 0 | 9,688.0 | 9,408.0 | 342,076.0 | 320,000.0 |
| and-evaluate | 100 | 0 | 9,354.4 | 9,316.8 | 13,763.4 | 3,200.0 |
| and-evaluate | 1,000 | 0 | 9,511.3 | 9,476.1 | 10,910.1 | 480.0 |
| prg-init | 1 | 0 | 8,276.0 | 7,996.0 | 342,628.0 | 320,000.0 |
| prg-init | 100 | 0 | 7,942.4 | 7,904.8 | 14,464.4 | 3,200.0 |
| prg-init | 1,000 | 0 | 8,339.3 | 8,304.1 | 11,846.6 | 720.0 |
| prg-session-init | 1 | 0 | 6,565.0 | 6,285.0 | 341,357.0 | 320,000.0 |
| prg-session-init | 100 | 0 | 6,233.4 | 6,195.7 | 12,932.8 | 3,200.0 |
| prg-session-init | 1,000 | 0 | 6,470.3 | 6,435.1 | 10,160.6 | 560.0 |
| prg-session-stream | 1 | 0 | 1,428.0 | 1,148.0 | 335,802.0 | 320,000.0 |
| prg-session-stream | 100 | 0 | 1,094.4 | 1,056.8 | 7,610.3 | 3,200.0 |
| prg-session-stream | 1,000 | 0 | 1,491.3 | 1,456.1 | 4,998.6 | 720.0 |
| prg-secret32 | 1 | 0 | 2,573.0 | 2,293.0 | 335,020.0 | 320,000.0 |
| prg-secret32 | 100 | 0 | 2,262.1 | 2,224.5 | 6,954.7 | 3,200.0 |
| prg-secret32 | 1,000 | 0 | 2,419.3 | 2,384.1 | 4,184.6 | 560.0 |
| prg-fill | 1 | 16 | 1,834.0 | 1,554.0 | 334,749.0 | 320,000.0 |
| prg-fill | 1 | 128 | 3,065.0 | 2,785.0 | 340,447.0 | 320,000.0 |
| prg-fill | 1 | 1,024 | 13,691.0 | 13,411.0 | 386,101.0 | 320,000.0 |
| prg-fill | 1 | 65,536 | 986,643.0 | 986,363.0 | 3,939,149.0 | 560,000.0 |
| prg-fill | 1 | 1,048,576 | 15,774,483.0 | 15,774,203.0 | 58,019,758.0 | 4,160,000.0 |
| eq8-garble-gate-only | 1 | 0 | 102,253.0 | 101,973.0 | 507,499.0 | 320,000.0 |
| eq8-garble-gate-only | 10 | 0 | 101,942.5 | 101,881.4 | 208,566.4 | 32,000.0 |
| eq8-garble-gate-only | 100 | 0 | 105,111.4 | 105,073.8 | 181,950.0 | 6,400.0 |
| eq8-garble-gate-only | 1,000 | 0 | 104,228.3 | 104,193.1 | 178,055.0 | 2,640.0 |
| eq8-evaluate-gate-only | 1 | 0 | 67,238.0 | 66,958.0 | 403,470.0 | 320,000.0 |
| eq8-evaluate-gate-only | 10 | 0 | 66,936.5 | 66,875.4 | 104,979.8 | 32,000.0 |
| eq8-evaluate-gate-only | 100 | 0 | 68,506.4 | 68,468.7 | 78,371.7 | 6,400.0 |
| eq8-evaluate-gate-only | 1,000 | 0 | 68,183.3 | 68,148.1 | 74,716.5 | 2,880.0 |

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
Even-sample integer medians round down half-instructions; all raw samples remain authoritative.

Required wall-clock statistics and peak-live-heap values are null because they
were not measured. Page capacity and traced host durations are separate fields.

Full private-protocol IC rows remain explicitly BLOCKED. Portable OT reference
qualification uses Wasmtime fuel, a different meter, and is reported separately.
