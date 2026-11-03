# Ashroot uncompressed Wasm scale

Bytes are uncompressed. Section columns are payload bytes; total includes all section framing. Conservative planning budget(s): 10,485,760 B (10 MiB); this is not a mainnet limit assertion.

| Cell | State | Tables | Ordinary indexes | FKs | Methods / Rust DTOs / Wire defs | Total MiB | Code B | Data B | Names B | Other custom B | Functions |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| selected-size-100-hylix-01:v1 | canonical-prepared | 100 | 400 | 100 | 7 / 8 / 8 | 7.086 | 7,150,908 | 246,406 | 0 | 22,619 | 5,680 |
| selected-size-100-hylix-i8-01:v1 | canonical-prepared | 100 | 800 | 100 | 7 / 8 / 8 | 7.979 | 8,037,222 | 296,558 | 0 | 22,619 | 6,184 |
| selected-size-100-hylix-joint-i8-api100-01:v1 | canonical-prepared | 100 | 800 | 100 | 107 / 208 / 20 | 8.587 | 8,637,127 | 296,558 | 0 | 57,204 | 6,321 |
| selected-size-100-minima-01:v1 | canonical-prepared | 100 | 400 | 100 | 7 / 8 / 8 | 4.827 | 4,720,277 | 302,261 | 0 | 33,144 | 3,438 |
| selected-size-0-nyxus-01:v1 | canonical-prepared | 0 | 0 | 0 | 7 / 8 / 8 | 0.218 | 190,162 | 24,565 | 0 | 12,531 | 346 |
| selected-size-1-nyxus-01:v1 | canonical-prepared | 1 | 4 | 0 | 7 / 8 / 8 | 0.323 | 281,147 | 42,125 | 0 | 13,607 | 418 |
| selected-size-10-nyxus-api100-01:v1 | canonical-prepared | 10 | 40 | 10 | 107 / 208 / 20 | 1.575 | 1,465,437 | 132,213 | 0 | 48,193 | 867 |
| selected-size-10-nyxus-reloff-01:v1 | canonical-prepared | 10 | 40 | 0 | 7 / 8 / 8 | 0.813 | 719,477 | 116,741 | 0 | 13,608 | 673 |
| selected-size-migration10-nyxus-01:v1 | canonical-prepared | 10 | 40 | 10 | 7 / 8 / 8 | 0.956 | 854,539 | 132,213 | 0 | 13,608 | 729 |
| selected-size-25-nyxus-01:v1 | canonical-prepared | 25 | 100 | 24 | 7 / 8 / 8 | 1.530 | 1,422,329 | 165,237 | 0 | 13,608 | 962 |
| selected-size-50-nyxus-01:v1 | canonical-prepared | 50 | 200 | 50 | 7 / 8 / 8 | 2.487 | 2,402,972 | 187,885 | 0 | 13,608 | 1,759 |
| selected-size-100-nyxus-01:v1 | canonical-prepared | 100 | 400 | 100 | 7 / 8 / 8 | 4.380 | 4,316,141 | 257,485 | 0 | 13,608 | 2,876 |
| selected-size-100-nyxus-primary-01:v1 | canonical-prepared | 100 | 0 | 0 | 7 / 8 / 8 | 2.178 | 2,126,132 | 139,277 | 0 | 13,608 | 1,970 |
| selected-size-migration10-nyxus-01:v2 | canonical-prepared | 10 | 40 | 10 | 7 / 8 / 8 | 1.073 | 959,772 | 149,093 | 0 | 13,877 | 809 |

Linked-unprepared rows failed canonical publication and establish no deployable capacity. Wire definitions are counted from each actual descriptor. Rust DTO counts require an explicit source/runtime record; ? means unrecorded. Metadata deduplication can reduce Wire definitions while preserving declared Rust DTOs. Each declared FK adds one reverse index; declared indexes/FKs may be empty at install.

## Matched marginal bytes per added table

Intervals hold source, SDK, build configuration, engine, row mode, indexes/table, relation setting, version, complete public Wire contract and prepared status fixed. These include the added indexes/FKs and fixture dispatch.

| From → to | Added tables | Added ordinary indexes / FKs | Total B/table | Code B/table |
| --- | ---: | ---: | ---: | ---: |
| selected-size-0-nyxus-01:v1 → selected-size-1-nyxus-01:v1 | 1 | 4 / 0 | 109,755.0 | 90,985.0 |
| selected-size-1-nyxus-01:v1 → selected-size-migration10-nyxus-01:v1 | 9 | 36 / 10 | 73,779.1 | 63,710.2 |
| selected-size-migration10-nyxus-01:v1 → selected-size-25-nyxus-01:v1 | 15 | 60 / 14 | 40,079.6 | 37,852.7 |
| selected-size-25-nyxus-01:v1 → selected-size-50-nyxus-01:v1 | 25 | 100 / 26 | 40,171.2 | 39,225.7 |
| selected-size-50-nyxus-01:v1 → selected-size-100-nyxus-01:v1 | 50 | 200 / 50 | 39,686.0 | 38,263.4 |

## Exact sources and axes

- `selected-size-100-hylix-01:v1`: hylix, varied, v1, 4 indexes/table, relations on; factory `51b3393031190e2ecd9b4bfc9aece68e22f4bc22`, SDK `481bafd811cc34abb6536f446e7f21c49e73026c`. Total budget remaining: 3,055,901 B. Wire: canonical publication.
- `selected-size-100-hylix-i8-01:v1`: hylix, varied, v1, 8 indexes/table, relations on; factory `51b3393031190e2ecd9b4bfc9aece68e22f4bc22`, SDK `481bafd811cc34abb6536f446e7f21c49e73026c`. Total budget remaining: 2,118,864 B. Wire: canonical publication.
- `selected-size-100-hylix-joint-i8-api100-01:v1`: hylix, varied, v1, 8 indexes/table, relations on; factory `51b3393031190e2ecd9b4bfc9aece68e22f4bc22`, SDK `481bafd811cc34abb6536f446e7f21c49e73026c`. Total budget remaining: 1,481,628 B. Wire: canonical publication.
- `selected-size-100-minima-01:v1`: minima, varied, v1, 4 indexes/table, relations on; factory `51b3393031190e2ecd9b4bfc9aece68e22f4bc22`, SDK `481bafd811cc34abb6536f446e7f21c49e73026c`. Total budget remaining: 5,423,830 B. Wire: canonical publication.
- `selected-size-0-nyxus-01:v1`: nyxus, varied, v1, 4 indexes/table, relations on; factory `51b3393031190e2ecd9b4bfc9aece68e22f4bc22`, SDK `481bafd811cc34abb6536f446e7f21c49e73026c`. Total budget remaining: 10,256,700 B. Wire: canonical publication.
- `selected-size-1-nyxus-01:v1`: nyxus, varied, v1, 4 indexes/table, relations on; factory `51b3393031190e2ecd9b4bfc9aece68e22f4bc22`, SDK `481bafd811cc34abb6536f446e7f21c49e73026c`. Total budget remaining: 10,146,945 B. Wire: canonical publication.
- `selected-size-10-nyxus-api100-01:v1`: nyxus, varied, v1, 4 indexes/table, relations on; factory `51b3393031190e2ecd9b4bfc9aece68e22f4bc22`, SDK `481bafd811cc34abb6536f446e7f21c49e73026c`. Total budget remaining: 8,834,711 B. Wire: canonical publication.
- `selected-size-10-nyxus-reloff-01:v1`: nyxus, varied, v1, 4 indexes/table, relations off; factory `51b3393031190e2ecd9b4bfc9aece68e22f4bc22`, SDK `481bafd811cc34abb6536f446e7f21c49e73026c`. Total budget remaining: 9,633,560 B. Wire: canonical publication.
- `selected-size-migration10-nyxus-01:v1`: nyxus, varied, v1, 4 indexes/table, relations on; factory `51b3393031190e2ecd9b4bfc9aece68e22f4bc22`, SDK `481bafd811cc34abb6536f446e7f21c49e73026c`. Total budget remaining: 9,482,933 B. Wire: canonical publication.
- `selected-size-25-nyxus-01:v1`: nyxus, varied, v1, 4 indexes/table, relations on; factory `51b3393031190e2ecd9b4bfc9aece68e22f4bc22`, SDK `481bafd811cc34abb6536f446e7f21c49e73026c`. Total budget remaining: 8,881,739 B. Wire: canonical publication.
- `selected-size-50-nyxus-01:v1`: nyxus, varied, v1, 4 indexes/table, relations on; factory `51b3393031190e2ecd9b4bfc9aece68e22f4bc22`, SDK `481bafd811cc34abb6536f446e7f21c49e73026c`. Total budget remaining: 7,877,460 B. Wire: canonical publication.
- `selected-size-100-nyxus-01:v1`: nyxus, varied, v1, 4 indexes/table, relations on; factory `51b3393031190e2ecd9b4bfc9aece68e22f4bc22`, SDK `481bafd811cc34abb6536f446e7f21c49e73026c`. Total budget remaining: 5,893,158 B. Wire: canonical publication.
- `selected-size-100-nyxus-primary-01:v1`: nyxus, varied, v1, 0 indexes/table, relations off; factory `51b3393031190e2ecd9b4bfc9aece68e22f4bc22`, SDK `481bafd811cc34abb6536f446e7f21c49e73026c`. Total budget remaining: 8,202,431 B. Wire: canonical publication.
- `selected-size-migration10-nyxus-01:v2`: nyxus, varied, v2, 4 indexes/table, relations on; factory `51b3393031190e2ecd9b4bfc9aece68e22f4bc22`, SDK `481bafd811cc34abb6536f446e7f21c49e73026c`. Total budget remaining: 9,360,424 B. Wire: canonical publication.

JSON retains hashes, exact paths, source status, complete build axes, protocol fingerprints and both total/Code budget arithmetic.
