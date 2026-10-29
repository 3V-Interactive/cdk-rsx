# Historical application comparison tools

The original RSX scenario canisters and run launcher are removed. Remaining
source includes the frozen scalar protocol, independent upstream control,
Wasm observer and `report-instructions.py` auditor. The auditor requires the
recorded source checkout; it intentionally rejects a mismatching current tree.

The [original workload guide](../../research/archive/docs/bench/app-scenarios/README.md)
describes those saved endpoint comparisons. Results live in the
[historical report catalog](../../research/archive/benchmarks/reports/README.md).
Use [current benchmarks](https://github.com/Neutrinomic/cdk-rsx/blob/b115bf754ece1d3f2aa0ee5671381163504e98f8/docs/benchmarks.md) for new qualification.
