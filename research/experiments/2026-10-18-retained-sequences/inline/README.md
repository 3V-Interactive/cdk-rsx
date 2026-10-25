# Rejected primitive inline hint

Commit `977471a` added only `#[inline]` to the integer StableHash implementations.
Three 100k cohorts, three trials per operation and 32-call sequence, fresh four
Wasm variants and all lifecycle/source guards passed. Hash mapping was unchanged;
three frozen hash-vector/equivalence tests passed. The change was reverted by
`b92a027` because it regressed performance.

Native warm-loop hot instructions rose 4,834,032 → 5,423,856 (+12.2%); full body
rose 6.1% and whole-call debit 2.8%. Independent lookup bodies rose by 39
instructions. Population rose 745,717,449 → 749,417,645 (+0.50%). Std HashMap
controls were identical. A single insert improved by 87 body instructions,
which does not justify the repeated-read regression.

Emitted Wasm explains the lost specialization: the prior out-of-line u64
StableHash function contains only the fixed eight-byte XXH64 arithmetic. Adding
the inline hint instead leaves calls to the generic `hash_bytes` function,
including its byte-length dispatch. Removing one wrapper was insufficient to
make the resulting compiled path better. No hash algorithm or ABI change is
needed to reject this candidate.

[All measured cases](comparison.md), [means/ranges](comparison.json), and
[raw samples/source/artifact receipts](raw.json.gz) preserve this negative result.
The tiled-layout source is restored; this hint is not part of the selected SDK.
