# Function optimization round 3

The first [combined candidate](combined/README.md) pairs independent evaluator
ANDs, fuses label finishing/XNOR construction and uses a private direct SIMD PRG
writer. It preserves each existing suite/profile's bytes, gates, tweaks, payloads
and counter limits. SDK/runtime and RRT source are unchanged.

The root-owned IC run passed all 79 populations with two actual samples and
independent reference outputs. The featureless GC equations and native PRG
wrapper remain deliberate reference controls. Counter 0 bodies, complete checked
updates and included page fees remain separate; whole garbling checks also
perform evaluator work. No full private-protocol or OT IC cost is inferred.

The [selected report](../../../benchmarks/2026-10-31-garbled-circuit-round3.md)
and [final evidence](final/README.md) add qualified eight-lane AES, scratch reuse
and independent-secret batches. Both 88-population images and the separate
counter image pass. The [AES screen](aes-screen/README.md) preserves the
intermediate result. [Constant-round expansion](rejected-constant-round/README.md)
was rejected: small primitive savings did not improve the combined equality
workload and increased module size. No live branch remains for that candidate.
