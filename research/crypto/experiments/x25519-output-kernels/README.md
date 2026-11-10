# Frozen X25519 output-kernel experiment and selected implementation

The 12-case experiment is frozen at `2c3f3718d4e57244d319e190214a553c59378ede` (candidate commit `995cdf03a08e18a30e5dee09b25477fa1b175739`, qualified source base `8417daef05b40271795867d70640506a1a3e6296`). `2c3f3718-experiment.patch.gz` (decompress before applying) is a binary-capable Git patch relative to that base; the original qualified source and experimental field source are retained as text. They are historical evidence and are not compiled by the selected library.

Canonical artifact: `/srv/shared/code/newstack/crypto/bench/artifacts/r4-x25519-kernels-20261026-r3`, installed SHA-256 `7ce9feb40a7b229b6ad3375e5efc6f2a7189c8781b9619f10cc1f9a174212f9f`. Independent N=100 whole/body/page instructions, with three identical fresh samples:

| Implementation | Whole | Body | Page fees |
|---|---:|---:|---:|
| Ordinary scalar | 202,678,696 | 202,252,556 | 480,000 |
| Qualified SIMD/global | 86,585,603 | 86,159,463 | 480,000 |
| Explicit output | 78,091,801 | 77,665,661 | 480,000 |
| Explicit output + u32 subtraction | 73,686,726 | 73,260,586 | 480,000 |

All 12 cases passed three samples. All 216 valid/invalid/mixed rows passed at N=1/2/3/5/100/500. A bounded winner profile reconciles with zero unexplained instructions and zero observer delta. The five per-step 160-byte copies are absent; remaining bulk operations occur only at group setup/exit. Dynamic charges fall from 5,218,795 in the earlier qualified profile to 122,795. The ladder frame falls from 2,736 to 2,256 bytes. Page/origin/instruction data are complete; bounded physical-stack detail is explicitly partial. These are measured experiment results, not a claim about an unbuilt selected artifact.

The selected normal API keeps `agree_independent`, `agree_one_local`, `Inversion` and caller-owned buffers/scratch. It uses the winning direct-output slot schedule and fixed u32 carry subtraction directly. `Kernel`, the extra selector APIs, the former ladder and unused wide-subtraction path are removed from compiled code. The benchmark returns to the original eight IDs. Shared Ed25519 field files are unchanged. The source-equivalence script checks selected multiply/square/carry operations against the qualified field and selected subtraction against the reviewed frozen experimental body. Final selected-branch Wasm qualification remains a separate root build.

Independent review: `/srv/shared/code/newstack/crypto/research/experiments/x25519-u32-kernel-review/`, FREEZE.json SHA-256 `def8e61e2da017ab5ae138fb425ec51e7b3aa6f89319c898fff77aad3a6a8c0c`. It reports no introduced source/math defect, a closed limb invariant R_i=radix_i−1+65,536, largest u64 intermediate 2,248,848,820,973,077,548 (<2^61), largest u32 scale 2,552,627,162 (<2^32), and full <3.5-radix narrow-subtraction additions <2^31 without underflow (top carry≤19, c19≤361). It includes independent modular/source-product/C checks. The selected subtraction body is arithmetically identical to that reviewed body.

Native gates retain RFC7748 vectors and iterations 1/1000, encoding/clamping/twist/zero-lane boundaries, full random 100/500 outputs, and 408 frozen OpenSSL 3.4.3 C-oracle answers. The eight-case fixtures compare every result at N=1/8/32/100/128/500 across all patterns and repeated/distinct inputs. They include raw-secret imports, workspace construction/drop/wiping in timed calls; raw inputs and expected/output fixture allocation are staged. The benchmark does not measure ingress of 100 raw key pairs as Wire bytes. No formal constant-time proof or promise to erase every compiler register/spill is made.
