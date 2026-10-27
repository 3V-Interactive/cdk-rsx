# Historical benchmark archive

For selected recorded qualification, use the
[current benchmark catalog](../../benchmarks/README.md).

| Directory | Purpose |
| --- | --- |
| [reports](reports/README.md) | Generated and comparative reports, indexed by original filename |
| [results](results/) | Earlier canister-operation measurements and compressed shard inputs |
| [native-results](native-results/) | Native byte-traffic, locality and scaling measurements |
| [retained-results](retained-results/) | Earlier native-collection IC measurements |
| [native-guides](native-guides/README.md) | Original offline workload descriptions |
| [artifacts](artifacts/) | Benchmark build/provenance captures |
| [rrt-artifacts](rrt-artifacts/) | Earlier RRT artifacts and receipts |
| [tools](tools/README.md) | Preserved offline native-report renderers |

The [historical measurement guide](measurement.md) describes earlier harnesses.
Some of those executables and collection implementations were removed. Reports
retain their original runtime and measurement scope; they do not establish
current API availability or a like-for-like current performance comparison.

Offline publishers in `bench/tools/`, `bench/four-way/` and this archive's
[tools](tools/README.md) can render archived inputs. Select a fresh output path;
they do not build or qualify today's runtime. Keep source identities, units and
missing measurements visible.
