# Function optimization round 2

The [generated cost table](../../../benchmarks/2026-10-31-garbled-circuit-round2.md)
separates raw bodies, complete checked updates and included page charges.
It reproduces from the exact JSON results using
`python3 crypto/bench/garbled-circuit/report_round2.py` at the repository root.

- **Keep:** two-word GF doubling, with unchanged frozen outputs. The selected
  GC build still uses BLAKE3 XOF4 and batched AES64.
- **Qualified alternative:** general-key AES32 improves small block groups and
  evaluator costs but makes four-hash garbling much more expensive. It is not
  the general GC recommendation.
- **Separate profiles:** caller-seeded ChaCha8/12 and a ChaCha20 control.
  Row and four-counter SIMD preserve each scalar profile's bytes. Reduced-round
  choices remain explicit and do not implement the frozen GC randomness suite.
  Cheaper secret-generation bodies do not imply cheaper full benchmark updates:
  the BLAKE3 and game fixtures have different post-counter checks.

[IC evidence](ic/manifest.json) contains the 79-population scalar/AES64/AES32
results and separate instrumented checks. [SIMD evidence](game-simd/manifest.json)
contains the 24 matched PRG cases, complete-output checks, six independent
terminal batch cases and an exact final-build equivalence receipt. The final
executable is byte-identical after adding those terminal cases to the ordinary
native-reference generator and updating documentation.

Independent [round-2](../review/round2-concise.md) and
[SIMD reviews](../review/game-simd-review.md) verify sources, byte outputs,
page/cycle ledgers and installed SIMD instructions. Mathematical source checks
are in [GF](gf/receipt.json) and [the SIMD proposal](game-simd/proposal/verification.json).
Native failures and final passing logs are retained; the fixture-count assertion
was updated from 44 to 50 after adding the six terminal cases.

The archives commit representative operation/probe traces plus hash indexes
covering every local original trace. Complete originals and full source/DWARF
archives remain at their recorded local paths. Historical absolute paths are
not fresh-build claims. No SDK runtime, allocator or RRT source changed; the
BLAKE3 optimizations remain default-off outside explicitly selected builds.
OT/full private-protocol IC rows remain blocked, with null costs. No wall-clock
statistics, peak live heap or production security claim is inferred.
