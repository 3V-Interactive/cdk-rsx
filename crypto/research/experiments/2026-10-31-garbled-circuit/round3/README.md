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

Next candidates are SIMD AES and bulk generation of independent query secrets.
Their source/model evidence is separate from measured, qualified choices.
