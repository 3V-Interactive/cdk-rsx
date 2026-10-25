# Principal direct object-width qualification

The selected candidate declares `Principal::OBJECT_SIZE = Some(30)` against SDK
`28a1d8dcd7bceddf49a771ad3f322eb59994a35c` (Store format 10). Its optional canonical
`FIXED_SIZE` capability remains unadvertised. Generated object fields gain direct
access; ordered Map keeps its existing profile. The rejected fixed-wire and Map
geometry variants are frozen historical experiments, not alternate runtime modes.

The auth/map fixture uses ordinary generated service bindings, opaque child memory
and one root. Its constructor chooses retained/stable placement. The second typed
fixture screens Principal's activated sequence object slots alongside u64 controls.
Both use the same pinned official `pocket-ic = 16.0.0` client crate and the existing
repository process-cleanup helpers. There is no custom PocketIC transport.

The original commands, executed before evidence was frozen, were:

```sh
bash research/experiments/2026-10-17-store-next/principal/build.sh baseline
python3 research/experiments/2026-10-17-store-next/principal/run.py baseline
# Apply the object-size declaration, then build the identical auth/map source.
bash research/experiments/2026-10-17-store-next/principal/build.sh object-only
python3 research/experiments/2026-10-17-store-next/principal/run.py object-only
python3 research/experiments/2026-10-17-store-next/principal/compare.py object-only
# The baseline wrapper restores the original Principal source in a try/finally.
python3 research/experiments/2026-10-17-store-next/principal/sequence-build.py baseline
python3 research/experiments/2026-10-17-store-next/principal/run.py sequence-baseline
python3 research/experiments/2026-10-17-store-next/principal/sequence-build.py object-only
python3 research/experiments/2026-10-17-store-next/principal/run.py sequence-object-only
python3 research/experiments/2026-10-17-store-next/principal/compare.py sequence-object-only
```

Build scripts source `ver1/tools/env.sh`, use the pinned compiler and explicit
native target, clear native Rust flags, use six jobs and disable incremental and
dev/test debug output. Each complete build freezes and verifies its inputs.
Evidence labels refuse an existing source manifest or IC result; preserve these
frozen receipts when reproducing in a separate checkout. Wasm and runner binaries
stay local; tracked artifact metadata and SHA256 receipts identify them.

Auth/map cases use 40 and 1,024 entries; sequence cases use 100 and 10,000 entries.
Both placements have three fresh installations at every population. Queries and
update-executed reads are separate modes. Instructions are `performance_counter(0)`
deltas around the root read/write scope. Ingress decoding, reply serialization,
installation and population are outside that interval. Native codec visits prove
path selection only. Management Wasm/stable capacities and Store logical/allocation
counters describe different memory quantities; none measures OS resident memory
or a migration peak. See [report.md](report.md) for decisions, limits and hashes.
