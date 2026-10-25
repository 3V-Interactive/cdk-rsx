# Accepted bounded-affinity mutation gates

This fresh qualification reuses the exact immutable expanded 512-step mutation
runner binary and byte-identical rooted app/protocol from the isolated experiment.
`runner-origin.json` identifies the executable and source. Runtime input config
compares baseline, pre-affinity and accepted bounded-affinity, both placements.

Discovery remains 128-operation endpoint batches: 512 insert/push steps, up to
2048 only if positive sequence backing growth is missing, and 128 pop steps.
The union of logical gate prefixes is replayed on all six binaries, three
snapshot-restored trials each. Every variant must execute an actual positive
block-byte sequence growth gate. IC committed capacity changes remain separate;
positive pooled backing allocation does not imply a Wasm/stable memory-grow call.

Build after production freeze with `build.sh accepted /srv/shared/code/icrustmem`,
then run `run.sh ABS_POCKET_IC_SERVER`. Original 96-sample and experimental
180-sample reports remain immutable. No workload or timing methodology changes.

Completed 180 verified calls with three identical trials per case. All source,
artifact and app-parity checks passed. Actual accepted +4096-byte backing-growth
calls were measured in both placements; no selected call grew IC memory capacity.
See [comparison.md](comparison.md) for full tables and remaining reuse/pop gaps.
