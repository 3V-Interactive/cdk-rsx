# Dependency-driven harness implementation

The starting unified repository revision is
`4da7591f6e408cf8833b4184f120b53a28a97520`, with SDK subtree
`e45ff5ed12f7eb4b9d723280240dd86256d5aa17`. The design and primary-source research
are in [tsys.md](../../../tsys.md); current commands and scope are in
[testing](../../../docs/testing.md).

## Cold-cache failure and correction

The previous [hosted control](https://github.com/Neutrinomic/cdk-rsx-harness/actions/runs/42861155792)
failed all eight lanes before measurement: the seed lacked `rustc-demangle`
required by the rebuilt Rust standard library. Fetching only the selected Wasm
target then exposed another omission: native `cpufeatures` was unavailable to
the canonical descriptor build. The builder now owns both preparation commands:
fetch the full locked package closure, then its target/build-std closure.

A fresh local seed prepared the initial 20 registered roots. The corrected
offline canonical compression build completed with source unchanged during
build and Wasm SHA-256
`66babc60ece49b232277e7356d64f936a0f3171af39ef650fb855672abdebd67`.
This was an edited local tree at the starting HEAD, not a clean-commit or
performance qualification. Registering the previously omitted Wire fixture
increased preparation to 21 roots; that complete preparation also passed.

## Review findings incorporated

The implementation uses Cargo metadata and existing proof input inventories,
with both base/current inputs and reverse prerequisite propagation. Review found
and corrected missing shared builder/environment edges, external compatibility
source inputs, cross-benchmark host helpers, benchmark unit-test inputs and
static checks incorrectly masking unknown functional ownership. New maintained
Cargo source areas must be registered or have a reasoned historical/vendor
exclusion. Root/shared prose can bypass compiler preparation; declared functional
text cannot.

Benchmark history uses registered task IDs, exact source/context admission and
the executing measurement adapter plus locked host dependencies. Uncovered
crypto changes block rather than inherit unrelated four-case timings. Missing
shards, duplicate ownership, wrong revisions, changing source and malformed
measurements fail admission. PR refreshes after main advances validate the
current base, head and tested merge; refresh results reach the PR through the
trusted summary comment and run link.

Raw logs, generated receipts and measurements remain in ignored run directories
or Actions artifacts. Source admission for 72 proof areas is not solver proof.
The four IC comparison adapters are integrated; 13 other benchmark comparison
adapters remain explicitly optional and blocked, while their native workspaces
are registered. Hosted validation is separate from the local controls above.
