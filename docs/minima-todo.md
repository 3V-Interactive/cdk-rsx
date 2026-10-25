# Minima algorithm inventory

The collection crate exports these thirteen additional algorithm directions.
The [collection API](../ver1/crates/cdk-rsx-collections-minima/README.md#paper-collections)
owns method signatures, caller obligations and algorithm limits.

| Complete | Direction | Implemented scope |
| --- | --- | --- |
| [x] | Ribbon | Standard static retrieval; not BuRR compression |
| [x] | Rateless IBLT | Encoder and decoder with durable bounded progress |
| [x] | Memento | Fixed-capacity integer point/range filtering |
| [x] | SetSketch | Independent exponential registers; cardinality and similarity |
| [x] | Breadcrumb | C=2 primary/overflow counting filter |
| [x] | QSketch | Distinct cardinality with immutable positive per-key weights |
| [x] | OmniSketch | Append-only S1 equality conjunctions |
| [x] | DDSketch | Fixed positive numeric range and exact zero |
| [x] | ExaLogLog | Dense t=2, d=24 registers and maximum likelihood |
| [x] | ZOR | Complete filter with mandatory exceptional-key auxiliary |
| [x] | Aeris | Bounded adaptive range filtering with complete backing keys |
| [x] | External graph sketching | Buffered vertex cutset sampler; not full connectivity |
| [x] | PHOBIC | Partitioned minimal perfect indexing with Compact seeds |

Each preserves Minima's exclusive aligned blocks, fixed encodings, rooted
ownership and borrowed workspace. Builders and progress are bounded; mutation
faults use IC rollback. Retrieval, approximate answers and membership remain
different contracts. Source-local provenance and NOTICE records identify the
primary algorithms, reference implementations and licenses. See the
[crate source](../ver1/crates/cdk-rsx-collections-minima/src/lib.rs) for exports
and [measurement](benchmarks.md) for comparing complete operation costs.
