# Heavy16 evidence

The [Store composition comparison](bench-2026-12-17-store-composition.md)
measures the recorded Store owner and the direct ledger across two SDK
revisions. It also checks rollback after rejected populated upgrades.
The [owner transition comparison](bench-2026-12-16-owner-transition.md)
measured the earlier Rechain adapter against the direct ledger.
The [earlier prototypes](bench-2026-12-16-rechain-pure.md) compared full-record
and compact-plan decisions.

The [IC Wire 0.34.10 comparison](bench-2026-12-15-wire-03410.md) measures
the default Nyxus workload alongside the [full-frame checks](../bench-2026-12-15-wire-dense.md)
and [application updates](../bench-2026-12-15-wire3410-apps.md).

The [Rechain merge review](bench-2026-12-15-rechain-review.md) compares main,
the PR default and direct recording. It also checks a populated main-to-PR upgrade.

The [direct Rechain storage experiment](bench-2026-12-12-rechain-direct.md) compares recording into Hylix with the default Nyxus history.

The [benchmark catalog](../README.md) selects the latest recorded comparison.
Its report owns the numbers; current guides own the measurement method.

The [Ashroot and SDK qualification](../../experiments/2026-11-03-ashroot-core/qualification.md)
records fresh default-Wire Nyxus/Hylix controls for the explicit optional
presence primitive and original SDK conversion errors. Both preserve complete
execution metrics; Hylix's total cycle charge differs by 684 cycles. Its shared
evidence package
retains raw traces, source closures and exact artifacts for both controls and
two rejected variants, alongside Ashroot's separate integrity/cost qualification.

The [LZ4 SIMD round](../bench-2026-10-30-lz4-simd.md) selects bounded vector
match extension after an inline scalar prefix. It keeps the upstream decoder,
exact packet bytes and unchanged complete workload/latency/page costs, with
separate actual-Wasm correctness and current-image recovery gates.

The [clock and packet-compression round](bench-2026-10-30-tripwire-round4.md)
selects synchronous turn-time reuse, bounded safe LZ4 and a shared receive
workspace. It retains the lower-instruction clock-only option, common-route and
compression tradeoffs, complete heap-page audits and actual lifecycle coverage.

The [validated-row and state-publication round](bench-2026-10-30-tripwire-round3.md)
records the selected combination, rejected generated-write and packet-parts
variants, exact complete costs and current-tooling lifecycle qualification.
The [earlier Tripwire optimization round](bench-2026-10-30-tripwire-optimization.md)
records compact peer integers, stack-backed admission and their measured
combination, with rejected packet layouts retained. Its complete Tripwire
comparison keeps raw and installed Wasm distinct; Wire's prior qualification
remains a separate scope.

The [shared SDK and Tripwire round 2](bench-2026-10-29-tripwire-round2.md)
qualifies the selected compact borrowing, packet lifecycle, packed-row and inline
reply changes in both modes. Wire remains the default; full costs and rejected
variants belong to that report. The [earlier byte-reuse experiment](bench-2026-10-29-tripwire-reuse.md)
retains its original controls and first port iterations.

The [Rechain V3 record-hook qualification](bench-2026-10-29-rechain-record-hooks.md)
records +3.22% replicated instructions with unchanged exact work, simulated
latency, calls and grown capacity. Queries are separate; the owned RAM world
closed only after its complete audit passed. The
[persistence-tooling guard](bench-2026-10-28-compatibility-tooling.md)
records unchanged instructions, heap fees, latency, calls and capacities for
its recorded build, alongside the separate populated upgrade qualification.
The [kernel preparation qualification](bench-2026-10-28-kernel-preparation.md)
records the selected Store and allocator changes, populated lifecycle checks,
and Hylix's instruction, latency and capacity gains alongside higher heap fees
and call counts. The
[SDK composition qualification](bench-2026-10-27-sdk-composition.md) retains its
unchanged controls. The
[previous crate cleanup](bench-2026-10-27-sdk-cleanup.md) retains its controls. The
[Takt authoring qualification](bench-2026-10-27-takt-ux.md) preserves its
separate controls and compiler-UX checks. The
[capability and recovery qualification](bench-2026-10-27-parity.md) retains the
earlier lifecycle coverage and its separate latency tradeoffs. The
[hash transition](bench-2026-10-26-hash-transition.md) retains the earlier
per-family controls and heap-only qualification. The
[Showtime qualification](bench-2026-10-24-showtime.md) retains its separate
SDK integration and companion lifecycle probes. Its
portable receipt index
maps unchanged selected JSON copies to their original local evidence paths.
The benchmark catalog retains the separate recorded Hylix qualification.

- `results/`: new complete runs from the maintained harnesses.
- `evidence/`: compact, hash-preserved qualification receipts needed by selected
  reports. Each capture index maps original paths to preserved files.
- [Experiment history](../../experiments/README.md): alternatives, decisions,
  failed runs and qualifications of older revisions.

The preserved receipts are exact copies, with their embedded historical
paths unchanged. They are not a complete raw trace archive or independently
replayable build package. The original selected raw captures remain local;
reproducing a run requires the recorded source, toolchain, server and harness.
