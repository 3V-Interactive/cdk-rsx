# HRRT Takt

Heap workflow machinery with ordinary execution records and shared immutable
payloads. One canister-wide Runtime uses the shared Reactor scheduler. Admission,
physical/logical call accounting, exact saved retry bytes, typed waiting visits,
producer authentication, deadlines and uncertain outcomes retain source behavior.
There is no persistent root, migration graph or restore hook; upgrades are
unsupported and discard state, while reinstall starts fresh.

Inner peer/coordination/event values use typed headerless Wire inside authenticated
Reactor frames. `encode_message`/`decode_message` are Wire helpers.
Public application calls also use bounded Wire; see the
[Wire guide](https://github.com/Neutrinomic/cdk-rsx/blob/b115bf754ece1d3f2aa0ee5671381163504e98f8/docs/wire.md). JSON remains the workflow source.
[Recorded benchmarks](../../../research/benchmarks/README.md) own result and
artifact scope; [initial port notes](../../../research/experiments/hrrt/notes-takt.md)
remain historical evidence.
