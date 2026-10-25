# Native Cell replacement screen

This standalone raw-Store probe uses explicit owner lifetime. It is a mechanism
screen, not an IC instruction benchmark, complete actor workload or Motoko
comparison. Compare proven SDK `218c0136` with the static native Cell setter
candidate, using identical probe/lockfile/compiler/flags. No cross-command cache
reuse or retained-root admission cache belongs in this experiment.

```sh
source ver1/tools/env.sh
CARGO_BUILD_JOBS=4 cargo run --manifest-path \
  ver1/research/probes/native-cell-set/Cargo.toml --release --locked
```

The 48 cases cover 1/16/64/128 native 320-byte heads, one/eight reads per head,
query/update/read-and-write commands and optional fixed module/map reads. Each
case has 1,000 commands and uses the same reclamation prepass for updates. Warmup
and complete final-value validation are excluded from measured time and traffic.

Keep executable/source receipts and five sequential alternating pairs. Check all
checksums, persistent write counts and bytes, transient allocations and complete
final values. For each write command, the static leaf proof should remove one
immutable region loan per replaced head; other cases preserve their region
counts. Backend reads and native wall time are reported separately. IC lifecycle
and full application performance gates remain required before promotion.
