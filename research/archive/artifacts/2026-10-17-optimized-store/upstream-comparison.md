# Frozen upstream Map reference

The selected RSX build is the qualified **005041 composition with Actor admission retained**, restored after the narrow no-Actor comparison. See the [restoration receipt](../2026-10-17-performance-candidates/no-actor/restoration.json) and [qualification](qualification.md). The tables retain the original point-build provenance.

The same 100,000-entry key trace, all 52 logical requests/results, inserted-key/neighbor checks and population lengths match across three trials on the same PocketIC binary. These tables reuse frozen upstream measurements; no new canisters were run.

**Body instruction intervals**, excluding Candid and host snapshots/verification. Upstream includes thread-local map access; RSX includes root scope entry/exit and ownership machinery. Read requests execute inside updates, not actual queries. Values are medians; hit/insert distributions cover eight positions and misses four positions.

| Case | Upstream direct | Upstream managed | RSX retained | RSX stable |
|---|---:|---:|---:|---:|
| lookup-hit | 467,497 | 474,822 | 388,999 | 202,454.5 |
| lookup-miss | 506,283 | 513,460 | 351,127 | 204,652 |
| insert-new | 721,299.5 | 732,455.5 | 657,306 | 626,980 |
| insert-new-rank-99999 | 683,993 | 695,932 | 620,489 | 633,298 |
| insert-new-split-candidate-rank-325 | 684,534 | 696,573 | 1,007,716 | 1,102,748 |
| insert-new-batch32-neighbor | 2,773,052 | 3,166,808 | 3,468,896 | 3,989,708 |
| insert-new-batch32-scatter | 8,332,715 | 8,759,923 | 10,722,431 | 10,282,531 |
| insert-new-batch32-append | 2,445,657 | 2,890,731 | 2,985,162 | 3,503,035 |
| predicate-find-first | 272,108 | 279,522 | 194,981 | 208,666 |
| predicate-find-middle | 49,190,980 | 58,219,328 | 52,367,245 | 54,020,666 |
| predicate-find-last | 93,405,620 | 111,442,270 | 95,813,603 | 99,023,976 |
| predicate-find-miss | 93,405,108 | 111,441,679 | 95,813,739 | 99,024,112 |

Direct upstream places its BTreeMap directly in stable memory; managed upstream uses its MemoryManager. Both upstream canisters are wasm32; RSX is wasm64, with rooted module ownership and retained/stable placement. This compares deployed stacks rather than isolating tree algorithms or pointer width.

Predicate find has matching ascending predicates/results but different value materialization: upstream LazyEntry reads a value only for the matching row, while the RSX fixture's pair cursor decodes each visited value. An upstream miss therefore reads no value payloads. The historical split-candidate key does not imply equivalent tree shapes. Batch 32 rows are complete one-call totals.

Exact raw inputs:

- [new-retained](points/new-retained/results.json) — `7c134ed364fb0037f72968e9f557d6a9af96ac45a3e39e4a651262956c902a05`
- [new-stable](points/new-stable/results.json) — `290d8a7e49bd72abbb00101eb89500a4b68b8a5afee1a5a2c8ddbd94657edc2d`
- [upstream-direct](../2026-10-16-upstream-map-points/measurements/upstream-direct/results.json) — `f9cd6a90acde15548a6e769175fbca8abb7b0b87a98bc2768bb07d116a20e590`
- [upstream-managed](../2026-10-16-upstream-map-points/measurements/upstream-managed/results.json) — `ca70b003f7b49983e975fb6f06197cdecc5dd8a77395349a49ac7e936b791c9a`

[Point comparison provenance](points-comparison.json); [methodology and materialization detail](../../2026-10-16-upstream-map-comparison.md).

Appendix helper SHA-256: `ab110048f8c88d0419f809fb57c2c63555a61808f396a16188a08c4a4a0e7702`. Frozen matching helper: `38e35debc5883e8da5628812b53d8d78c4c5555d67e959572b0b3336339a6666`.
