# Rateless IBLT implementation provenance

Reviewed 2026-10-21 against Yang, Gilad and Alizadeh,
[Practical Rateless Set Reconciliation, arXiv:2402.02668v3](https://arxiv.org/html/2402.02668v3),
sections 3, 4.1, 4.2 and 4.3; SIGCOMM 2024,
[DOI](https://doi.org/10.1145/3651890.3672219).
The paper's arXiv distribution uses its perpetual nonexclusive license; no paper
text, images or downloaded source archive are redistributed here.

The authors' [official Go reference](https://github.com/yangl1996/riblt) was
reviewed at commit `4afa6bc06cb2237d9ea273a51d97a7e05b3f573b`:
`mapping.go`, `encoder.go`, `decoder.go` and `symbol.go`. Its MIT notice appears
below because the inverse-CDF mapping expression and multiplicative PRNG are
translated from that implementation. Heap mechanics and persistent bounded
progress are written for Minima. The tests contain independently evaluated
fixtures from the pinned Go mapping expression (Python `math`, not a run of the
Go binary), a direct per-source stream oracle and exact signed-set oracles.
The existing pinned XXH64 implementation supplies checksums over u64 LE IDs.

## Implemented model and limits

- Immutable sets of distinct 64-bit IDs, imported in globally strict sorted order
  before the first symbol; at most 1,048,576 IDs and 4,096 imports per call.
- The reference alpha=1/2 mapping starts at zero and advances using
  `prng *= 0xda942042e4dd58b5` modulo 2^64 and
  `ceil((i + 1.5) * (2^32 / sqrt(float(prng) + 1) - 1))`.
  Positive-step clamping and saturating indices define degenerate/overflow edges.
  Emitted indices stay below 2^22; rounded floating-point equality cannot cause
  a repeated-index loop. These edge extensions are pinned in the contract.
- Source and target versions, checksum seed, exact set sizes and symbol index
  must match the admitted session. Versions name immutable snapshots; these
  numeric names are not content authentication or live snapshot locks.
- XOR/checksum/signed-count peeling, stable priority heaps and persistent partial
  progress. Work requests are 1–4,096 units. An encoder unit consumes one source
  mapping event; decoder units inspect one record, apply one mapped peel, or
  advance one phase. Heap repair touches logarithmically many 40-byte records.
  Each heap has at most 2,097,152 entries (21 levels). An append may allocate and
  initialize a whole 64 KiB block in addition to these record accesses.
- Explicit symbol (at most 4,194,304) and recovered-difference admission limits. Exhaustion remains
  incomplete. Duplicate recovered IDs, impossible signs/counts and malformed
  envelope metadata reject or block. Complete results require all received
  residuals (including symbol zero's XOR, checksum and count) to be zero and the
  recovered signed count to match the admitted cardinality difference.
- Results are recovered signed IDs, not application payloads. `+1` is source-only,
  `-1` target-only. Results cannot be read before Complete. An application must
  fetch/validate any content identified by those IDs separately.
- This build uses noncryptographic seeded XXH64, not keyed SipHash. It does not
  promise the paper's malicious-workload defense or authenticate forged streams.
  Checksum collision can prevent recovery or, with small probability, produce a
  false completion; no checksum design certifies an adversarial peer's inventory.
- The decoder rescans its bounded received prefix after peeling. It does not
  claim the official reference's linear-in-mapping-events decoder complexity.
  There is no complete-inventory cost claim or IC instruction qualification.

The shared Root and move-only encoder/decoder descriptors must be fields of
private root-attached Nyxus Data. Each descriptor contains only FixedVec owners
and inline configuration/progress; no transient Global heap storage is retained.
Provider reopening is covered natively; actual KEEP, rollback and IC cost checks
belong to the integrated fixture. Mutation faults trap, with IC rollback; native
callers must discard an aborted image. There is no undo journal. Narrow reads
copy 40-byte heap entries, 24-byte cells or 16-byte results. They do not imply
first-read fee eligibility on repeated 4 KiB accesses or across executions.

## Upstream MIT notice

Copyright 2024 Lei Yang

Permission is hereby granted, free of charge, to any person obtaining a copy of
this software and associated documentation files (the “Software”), to deal in
the Software without restriction, including without limitation the rights to
use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of
the Software, and to permit persons to whom the Software is furnished to do so,
subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED “AS IS”, WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
