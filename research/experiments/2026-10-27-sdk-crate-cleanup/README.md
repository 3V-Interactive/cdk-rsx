# SDK crate cleanup — 27 October 2026

The SDK audit found useful roles for all original packages. This round removes
unused APIs and moves code to its proper owner rather than deleting active
engines, safety checks or optional protocols. Current API guidance belongs to
the SDK crate map and package READMEs.

## Selected changes

- Delete the no-op codec allocation scope and unused Nyxus GlobalAlloc adapter;
  retain ordinary Runtime allocation and the explicit Nyxus allocator.
- Move OwnedRecord unchanged to the new Collections proc-macro package. Preserve
  its fieldwise proof, scoped ownership behavior and source-policy coverage.
- Move checksum-oriented native graph diagnostics and their two oracle tests
  into the graph benchmark, leaving reusable storage and adjacency in the SDK.
- Move Reactor/Takt profiling labels to their orchestration owners, preserving
  IDs, names and disabled/enabled scope behavior.
- Put bootstrap marker/catalog constants in Platform. Preserve numeric values,
  startup order and raw guard instructions; qualify the new imported source.
- Remove the unused compiler-version export and update current navigation.

The shared Collections root policy remains intentionally unchanged. Making it
owner-specific requires a separate proof-preserving design. Generic retained
byte APIs, Hylix Plain, Candid service helpers and management transform closures
are not deleted merely because current applications do not exercise them.

## Verification boundaries

SDK source is 65ea04622ab5eff96363deb167dad74b20bcdf95, based on 33f54b62.
Source review found no retained field, algorithm or ownership behavior change.
Policy hashes deliberately change: equal layouts do not authorize opening an
older source image. No compatibility bypass or old-format adapter was added.
Native, compiler, actual IC lifecycle and complete performance checks answer
separate questions; measured results are recorded with their own artifacts.

The prior Heavy16 controls remain attached to their original exact binaries and
source receipts. The candidate is built at the same physical source paths with
the same frozen PocketIC binary and workload; the baseline is reused by verified
hashes, not relabelled as a fresh build.

The [complete qualification](../../benchmarks/heavy16/bench-2026-10-27-sdk-cleanup.md)
records the actual native, IC and matched performance results.
