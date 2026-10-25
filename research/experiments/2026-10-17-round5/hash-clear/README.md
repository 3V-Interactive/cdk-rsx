# HashMap and HashSet bounded structural clear

Baseline: `a861045`, measured suite `2026-10-17-041451`. The frozen
[manifest](manifest.json) identifies the two-file [candidate patch](candidate.patch).
Source review is complete; candidate native execution and IC measurements are
pending. This directory contains no alternative production implementation.

The candidate drains a cursor-order prefix directly from the existing directory:
ascending branch child, last leaf group, then collision-chain head. It spends one
budget unit per removed entry and stops visiting later children once exhausted.
The existing 64-bit hash and sixteen-nibble directory bound recursion independently
of collection size. No key or value decoding, hashing or equality is needed.

Each entry retains the existing `release_entry` implementation, which releases
every saved key/value reference occurrence before freeing its private or ordinary
payload. Surviving partial leaves and changed ancestors are written once during
the traversal; emptied nodes are freed. The final root/length publication keeps
the collection resource identity. Normal keyed removal, persisted formats,
scoped APIs and generic Store interfaces are unchanged.

No application callback runs while an emptied child awaits removal from its
parent. The whole clear remains inside the existing mutation boundary: a failure
traps and relies on IC rollback. Zero budget keeps the original immediate no-op
behavior; positive budgets admit the saved resource. Existing free, graph-release
and node-write operations still revise metadata and invalidate cursors. This is
not a claim that clearing has only one metadata write or revision increment.

The six focused tests exercise exact surviving cursor order on wide directories,
deep paths and collision chains; zero/empty budgets; stale cursors; disabled
hashes and decoders; HashSet key references; root aliases and duplicate key/value
reference occurrences with mixed pooled/ordinary payloads; opposite-placement
children; reopen/refill; and whole-message rollback.

The separate [native diagnostic](diagnostic/hash_clear_diagnostic.rs) delegates
the exact u64 codec and hash, counting hash/decode/equality calls and successful
backing operations outside its logical checks. Measurement runs the same source
before and after the patch. These counters establish removed work; actual IC
instructions come from the unchanged complete HashMap/HashSet benchmark screen.
See [clear analysis](../clear-analysis.md) for evidence and remaining costs.
