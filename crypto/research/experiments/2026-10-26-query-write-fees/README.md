# Ordinary query heap-write charges: actual pinned-binary control

Four actual profiled calls on 26 October 2026, using PocketIC SHA256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.

| Call | Written 64 KiB regions | Complete instructions | Page instructions | Access | Dirty |
| --- | ---: | ---: | ---: | ---: | ---: |
| Ordinary query `q1` | 1 | 80,510 | 80,000 | 80,000 | 0 |
| Ordinary query `q2` | 2 | 160,514 | 160,000 | 160,000 | 0 |
| Update `u1` | 1 | 160,510 | 160,000 | 80,000 | 80,000 |
| Update `u2` | 2 | 320,514 | 320,000 | 160,000 | 160,000 |

Each first write in an ordinary nonreplicated query pays the real access charge
of 80,000 instructions per region. The additional dirty charge applies to the
updates. This result is established by native debit rules and reconciled complete
ledgers, independently of the empty query dirty-page bitmap. Normal Wasm/API work
is also charged: 10/14 static instructions plus 500 for the empty reply. No costs
were subtracted. Query cycle debit was zero; update cycle debits were 6,825,020
and 7,145,028. Cycle accounting remains distinct from instruction charges.

The [C source](control.c) contains only volatile `store8` writes at addresses
65,536 and 131,072 followed by `ic0.msg_reply`. It has no SDK, allocator, argument
copy, reply buffer, root, setup call or data initialization. The module has three
64 KiB wasm64 memory regions and a 64 KiB stack that its emitted functions do not
use. [Disassembly](control.disassembly.txt) confirms exactly six direct stores
across the four functions, with no stack access or bulk-memory operations.
The actual profiles touch only regions 1/2. Distinct fixed-length query callers
ensure physical execution rather than a cached query reply.

The 489-byte [Wasm](control.wasm) SHA256 is
`0fcf227fbc966a1c0ea255e42be135823e443f4ad687c11aa65fc20d1fd17758`.
Source SHA256 is
`340a02b2fded6fb7c9ebba5d6d3c2f24fedc8c1e533072024525168ce65c8b02`.
The [build receipt](build-receipt.json) retains exact compiler/linker identities,
commands, artifact hashes and memory-layout checks. No Cargo or shared build
target was used.

The [summary](results/summary.json), per-call ledgers, exact compressed native
traces under `results/traces/`, and session/catalog receipts retain all evidence.
Every complete ledger reconciles with zero unexplained instructions. Query rows
are `not_applicable`; update rows are committed. The independently owned server
exited successfully, its temporary state was removed, and its redundant binary
copy was removed after verifying its hash. The frozen source executable remains
untouched.

This establishes ordinary nonreplicated query behavior for the exact measured
binary/configuration. Composite queries have a distinct modification-tracking
policy and are outside this four-call control.
