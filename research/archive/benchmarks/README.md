# Historical benchmark archive

For selected recorded qualification, use the
[current benchmark catalog](../../benchmarks/README.md).

| Directory | Purpose |
| --- | --- |
| [reports](reports/README.md) | Generated and comparative reports, indexed by original filename |
| [native-guides](native-guides/README.md) | Original offline workload descriptions |
| [rrt-artifacts](rrt-artifacts/) | Earlier RRT source notes |
| [tools](tools/README.md) | Preserved offline native-report renderers |

The [historical measurement guide](measurement.md) describes earlier harnesses.
Some of those executables and collection implementations were removed. Reports
retain their original runtime and measurement scope; they do not establish
current API availability or a like-for-like current performance comparison.

Raw archived inputs and binary captures are no longer versioned. Offline
publishers in `bench/tools/`, `bench/four-way/` and this archive's
[tools](tools/README.md) require local inputs and an ignored output path. They
do not build or qualify today's runtime. Keep source identities, units and
missing measurements visible in retained notes.
