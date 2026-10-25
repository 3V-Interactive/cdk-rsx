# A Native Persistence Store for Modular Rust Canisters

The canonical whitepaper is [ver1/design/kernel.md](ver1/design/kernel.md).
The selected native runtime lives in `ver1/crates/`; Reactor, Rechain and Takt
live in `rrt/crates/`. Research retains frozen experiments and measurements.

One root owns opaque module memories. Transient services bind independently and
use scoped capabilities to access native retained data. Compiled representation
certificates and explicit owner-local version conversions protect KEEP upgrades.
No per-entry Store serialization or ownership graph remains.

Start with [convention.md](convention.md) and the [implementation status](ver1/docs/status.md).
Experimental stable records and collections share this module tree, with one
decoded module record per frame and collection-owned read windows. The objective
is fewer metered instructions, keeping stable-specific buffering and metadata
when they save more than they cost. Their RRts
workload passes correctness and drained-upgrade gates but needs substantial
performance work. Full drain remains the default upgrade policy; native RRT has
a narrow opt-in for source-pinned local work. Unresolved remote handlers remain
unsupported. The whitepaper distinguishes implemented behavior from proposals.

The isolated fresh stable-working-set experiment is documented in
[its research note](research/experiments/2026-10-20-stable-working-set/fresh-buffered/README.md).
Its native typed-record proof and codec-backed RRts adapter are separate evidence;
the selected baseline results do not transfer to that experimental design.
Its dense-buffer variant packs initialized slots in separate 64 KiB payload
allocations; its measurements must be distinguished from the frozen dirty-only
cache result described in the whitepaper.
The isolated inline-loan variant replaces common stable Cell loan bookkeeping
allocations with four inline live slots and dynamic overflow, preserving Cell
ownership exclusion and frame epochs. Its qualified component result is recorded
in the whitepaper; actual-main integration remains a separate gate.
