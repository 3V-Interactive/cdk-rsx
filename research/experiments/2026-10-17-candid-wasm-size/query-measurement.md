# Actual query codec measurements

The `measure-queries` feature includes `measure-codecs` and adds three query
probes for the same DTOs used by measured update endpoints 001, 065 and 127.
Their generated Candid signatures return `QueryCodecReport`, whose `reply`
field contains the original endpoint's encoded echo reply. The interface
truthfully describes the report rather than advertising an ordinary echo.

Each query uses the existing `measurement::decode` wrapper and calls the
existing `measurement::encode` helper in its body. Those counter boundaries
are unchanged. The report returns decode, encode and adjacent-counter deltas,
input and original reply lengths, and the transient sequence number. Building
and encoding the outer report occurs after the recorded intervals. These
measurements therefore describe the original SDK codecs during query execution,
not the complete report query cost.
The root read guard is dropped before the measured encoding, as it is for the
ordinary typed echo endpoints.

The host runs three samples from a fresh installation's committed state, then
one matching ordinary update, then three queries from that committed update
state. It checks the original inner reply bytes exactly against the original
request on every call. Fresh queries each return sequence 1, the update commits
sequence 1, and subsequent queries each return sequence 2. Query observations
are read in the same reply; a later query cannot retrieve discarded writes.

Every timed query uses a different deterministic ten-byte caller principal.
The same caller schedule is used for both revisions, keeping endpoint and
argument bytes fixed. Caller identity is part of the pinned replica's query
cache key and PocketIC's operation identity, so repeated results cannot replace
the measured executions. The protocol was reviewed against PocketIC 16.0.0's
IC revision `fc21803c3c3a8dd452b3b58b959751c41fecb89c`.

Build both baseline and candidate with this same fixture revision. Existing
update-only artifacts are not a matched query baseline. From the worktree root:

```sh
python3 research/experiments/2026-10-17-candid-wasm-size/measure_instructions.py \
  query-baseline research/experiments/2026-10-17-candid-wasm-size/artifacts-query-baseline \
  --queries --residency-sweeps 3 \
  --config 'patch.crates-io.candid.path="/srv/shared/code/icrustmem/ver1/.cargo-home/registry/src/index.crates.io-1949cf8c6b5b557f/candid-0.10.38"' \
  --config 'patch.crates-io.candid_derive.path="/srv/shared/code/icrustmem/ver1/.cargo-home/registry/src/index.crates.io-1949cf8c6b5b557f/candid_derive-0.10.38"'

python3 research/experiments/2026-10-17-candid-wasm-size/measure_instructions.py \
  query-candidate research/experiments/2026-10-17-candid-wasm-size/artifacts-query-candidate \
  --queries --residency-sweeps 3
```

Cargo overrides are passed to runner, descriptor and Wasm builds and to both
source-receipt metadata calls. The helper preserves existing output, records
source hashes before and after building, and rejects a changed source snapshot.
It runs the existing update measurements unchanged, then writes actual query
results to `query-instructions.json` with the installed module hash and server
provenance. There are nine method/payload cases and, by default, 54 timed queries
plus nine matching updates.

Optional residency sweeps use a separate freshly installed canister. Each sweep
calls all 64 distinct update endpoints with their generated small payload and
checks exact replies. Status observations before and after each sweep report
`memory_metrics.wasm_memory_size` in bytes and 64 KiB Wasm pages. This is the
committed grown linear-memory extent, including codec/type state, allocator and
runtime. It does not isolate live allocations or header-cache storage, and a
flat extent does not prove that retained allocations are zero. The sweep does
not contaminate the fresh or post-update query cases. The SDK's fixed 14 MiB
transient arena makes a flat extent especially weak evidence about small retained
codec allocations.
