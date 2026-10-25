# Preflight before the full campaign

Native checks passed for the retained, stable and ordinary-heap RSX fixtures,
upstream stable fixture and typed runner. Three observer structural tests passed;
the default observer still produces byte-identical outputs for all four prior
qualified input Wasms (see observer-default-identity.json).

All four freshly built Wasms installed in PocketIC16. The size-100 smoke passed
all twelve scenarios, including three distributed 32-call traces. The observed
and original artifacts produced identical actions, outcomes, affected state and
memory capacities. The reporter accepted all 48 observed intervals (428 actual
business updates), exact six-counter deltas and cross-control state agreement.
A separate 428 original-artifact updates supplied the behavior identity check.
This preflight checks functionality; final performance qualification comes from
the separately frozen full-size campaign and its before/build/run source guards.
