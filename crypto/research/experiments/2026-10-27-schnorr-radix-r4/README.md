# Schnorr radix computation experiments

See the [measured report](../../benchmarks/2026-10-27-schnorr-radix-r4.md) for the
selected algorithms and limitations, and the [qualification packet](qualification/README.md)
for exact inputs, artifacts, raw calls, profiles and checks.

The [field prescale note](reviews/field-factor-note.md),
[integer checker](reviews/field_factor_check.py) and
[original receipt](reviews/field-factor-check.json) preserve the rejected source
candidate. Its arithmetic was correct; compiled IC charges increased. The
runtime retains the original field implementation.
