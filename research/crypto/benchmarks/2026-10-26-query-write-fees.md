# Ordinary query heap writes — 26 October 2026

Four actual profiled calls confirm that an ordinary query's first heap write
pays the access debit but no additional dirty debit. Updates pay both. Normal
Wasm and API instructions remain included.

| Call | Written 64 KiB regions | Complete instructions | Access fees | Dirty fees |
| --- | ---: | ---: | ---: | ---: |
| Ordinary query q1 | 1 | 80,510 | 80,000 | 0 |
| Ordinary query q2 | 2 | 160,514 | 160,000 | 0 |
| Update u1 | 1 | 160,510 | 80,000 | 80,000 |
| Update u2 | 2 | 320,514 | 160,000 | 160,000 |

The fixture contains direct volatile stores at addresses 65,536 and 131,072,
followed by an empty reply. It uses no SDK, allocator, argument copying, reply
buffer or touched stack. Query callers differ to prevent query-cache reuse.
All four native ledgers reconcile with zero unexplained instructions. The
query debit rules explicitly contain only heap access; this conclusion is not
inferred from an absent dirty-page bitmap. Query cycle debit is zero, separate
from its instruction budget.

Measured PocketIC 16.1.0 SHA-256:
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
The 489-byte fixture Wasm SHA-256 is
`0fcf227fbc966a1c0ea255e42be135823e443f4ad687c11aa65fc20d1fd17758`.

The [evidence packet](../experiments/2026-10-26-query-write-fees/README.md)
preserves the C source, build/disassembly receipt, complete profiles, exact
binary/catalog identities and server closure. Composite queries have a different
modification-tracking policy and are outside this control. See the
[measurement contract](../measurement.md) for charging units and attribution.
