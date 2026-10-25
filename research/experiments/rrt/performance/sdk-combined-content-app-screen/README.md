# Combined candidate: populated SDK application gate

Candidate `3a2c1606` passes 2,568 calls across 96 aggregate rows, at 100 and
100,000 records with three trials. It combines ranked-edge bookkeeping, native
ValueSlot, inline workflow payloads, reference-free Cell replacement and RRT
parity fixes. The RRT libraries are not exercised by this application screen.

Every action, outcome, population count and inspected before/after state matches
the adopted phase-three control. Every measured instruction case is equal or
slightly lower; this is a regression check, not a material speedup claim.

| Control | Summed complete endpoint instructions versus phase three |
| --- | ---: |
| RSX native retained | −0.00167% |
| RSX stable | −0.00169% |
| Ordinary heap | Exactly unchanged in every case |
| Upstream stable structures | Exactly unchanged in every case |

Measurements include all calls and do not subtract a no-op cost. Original versus
observed endpoint checks, source guards, artifact hashes and report audits pass.
The SDK shell profile and builder use verified Cargo content fingerprints;
unchanged generated workflow inputs are covered separately by the generator
regression. Compilation used 16 jobs with an exclusive target directory; the
runner used four concurrent jobs. Build time includes the one-time conversion
of this target's older timestamp fingerprints and is not a warm-build comparison.

[Receipt and per-control comparisons](receipt.json) record the source revision
and raw-data hashes. The archived samples contain instruction counts, observed
cycles and memory measurements. This screen does not qualify every collection
operation, IC upgrades, or the candidate's heavy RRT performance. The original
executable artifacts remain in the ignored run archive.
