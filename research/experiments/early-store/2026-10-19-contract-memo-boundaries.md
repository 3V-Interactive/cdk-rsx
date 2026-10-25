# Remaining contract memoization boundaries

Read-only findings at combined SDK `8efd07be`, 2026-10-19. The adopted prefix
hash states and ModuleRef child-contract reuse remain in place. No additional
implementation, build or timing measurement was performed for these findings.

1. **Share a named value/object digest pair.**
   `codec/graph.rs:82` and `:85` each construct a fresh 1,024-entry traversal
   context. Generated `Persistent` contracts (`cdk-rsx-store-derive/src/graph.rs:47`)
   and native Cell (`retained/cell.rs:219`) and Map (`retained/map.rs:229`)
   independently force both projections. ModuleRef's value and object descriptors
   both contain `R::GRAPH.object()` (`module/reference.rs:268`), establishing
   real overlap between the two walks. One compiler-memoized pair could reuse
   the existing cache, whose key already includes type anchor and projection.
   Public value/object constants would select their respective result.

   This is the smallest candidate. Reset the visit budget before the second
   root, preserve cached-height and recursive ancestor checks, and never reuse
   zero digests from a `hashing=false` validation context. Cache saturation must
   keep its current traversal fallback; sharing capacity may reduce cache space
   available to the second projection. First compare exact digests and hash/visit
   counts on shaped module roots, recursion/depth boundaries and saturation.
   A small cross-crate const-build comparison should precede a Fourcans build.

2. **Reuse validated, nonrecursive native child summaries at wrapper constants.**
   Native derive emits an ABI and descriptor but no named complete digest
   (`cdk-rsx-store-derive/src/native.rs:148` and `:257`). Cell and native collection
   contract constants consequently start new full walks of their slot graphs.
   The current `contract_from_children` helper (`codec/graph.rs:96`) only accepts
   unanchored wrappers; ModuleRef/Versioned use that safe boundary already.

   A separately compiled child digest with its height and recursion summary
   could permit anchored Cell/collection composition when the child is proved
   nonrecursive. Adding an outer anchor cannot alter a DAG's backreference bytes.
   Recursive children must retain the complete existing traversal and ancestor
   checks. Reusing a child hash blindly, removing an anchor, or trusting reference
   rank alone is insufficient: representation graphs and owning graphs are
   distinct contracts. Such a summary must preserve full validation and depth
   bounds. This is a larger follow-up, with no measured benefit established.

These are compile-time hypotheses. Neither changes persisted contracts, moves
validation to runtime, supplies a dummy hash or just suppresses an evaluator lint.
