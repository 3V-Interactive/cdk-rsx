Publication navigation: [file manifest](copy-review.manifest.json), [evidence packet](copy-review.tar.xz), [offline verifier](../verify.py). The exact original note is packet member `copy-review/notes.md`. This presentation copy remaps local Markdown links to the manifest; its commands and paths retain original provenance. See [publication errata](publication-errata.md) for qualifications.

# Copy and initialization gap probe

The independent paper reviewer selected a bounded missing matrix after reading
the existing raw/allocator/collection/RSX evidence. The parent authorized this
additional standalone experiment. No production SDK source was changed and no
subagents were used. The user's game document was not read or hashed.

## Exact scope

The no_std wasm64 module uses the frozen raw study's build recipe and pinned
compiler, with its own detached worktree and private target. Base commit is
`95dc786efb730dc840a4419c5ee408dbe7b82cee`. Installed module SHA256 is
`076b5e9203e4987ad586476e2d932290a6294a6e457b40116c07ec1ccd6e7aba`.
Build/source/compiler/metadata receipts are in `artifact/`. This is not a prepared
SDK endpoint and supplies no allocator, root, codec, executor or upgrade contract.

Actual commands in `worktrees/copy-review/copy-probe/` were `python3 build.py`,
`node --check measure.mjs`, then `node measure.mjs`. The independent retained-trace
check is `python3 results/copy-review/audit.py` from the experiment scratch root.
Output directories are deliberately unique; the builder and measurement session
refuse to overwrite existing receipts. Reproduction needs an empty corresponding
output directory, not reuse of the frozen run. `artifact/source/` retains the
exact Rust, Cargo and build inputs; `measure.mjs` retains the exact run harness.

There are 24 successful scenarios, each with a separately traced first call,
one untraced warmup, then 32 consecutive separate update calls. Two selected
instruction-profile calls add two rows: 50 traces, 794 physical rows in total.
Every selected first and all 32 repeated complete totals agree. The first and
last-of-32 Counter0 intervals also agree; intermediate intervals were not exported.
The audit checks the installed hash, distinct physical execution identities,
committed dispositions, complete counters, no drops/truncation, exact expected
region sets, and the page fee arithmetic. The owned session shut down in finally.

## Geometry, valid memory and protocols

The emitted WAT has six 64-KiB memory64 growth pages. Stack is `[0,65536)`;
destination is the distinct live static object `[65536,196608)` (regions 1,2);
the diagnostic record is `[196608,196624)` (region 3); source is
`[262144,393216)` (regions 4,5). Both buffers are aligned to 64 KiB and hold
131,072 valid bytes for the actor lifetime. The source is densely zeroed in a
prior committed setup call. No allocation is reset, freed or moved. Copy ranges
are bounded by request length <= 65,537; the shifted range starts at offset 65,535,
so its largest admitted range ends exactly at the buffer's end. The two objects
cannot overlap. WAT proves real memory.copy/memory.fill and no linear-stack
traffic in measured kernel exports. Only the separate info export uses the stack.

All measured requests are all-zero raw bytes, accepted only up to the explicit
length bound. Each reply contains exactly the same number of zero bytes. API
copy reads the actual argument via msg_arg_data_copy. Rust copy ignores argument
contents and reads the earlier populated source object, whose source regions are
charged in the measured call. Zero-prefix/zero-capacity generate zeros. Matching
bytes for this workload do not establish end-to-end semantic equivalence. An
untraced counterexample uses request `[127]`: API echo replies `[127]`, Rust's
source-copy replies `[0]`. These are different services, not an optimization
replacing actual argument acquisition.

The prefix/capacity comparison isolates explicit initialization of reserved
scratch storage. It does not measure Vec allocation or claim initialization
may be omitted for bytes that will be exposed or read. Every returned byte is
initialized. An ordinary allocator and its metadata would add separate work.

## Counters and complete calls

Each measured endpoint brackets the kernel with two performance_counter(0)
calls, then writes a diagnostic record and appends the reply. Complete totals
include both counters (400 instructions total here), bound checking, the
diagnostic's 160,000-instruction access/dirty charge, reply copying and all other
work. The diagnostic region is disjoint from source and destination.

Counter0 is a metering debit interval. It includes kernel page/API/bulk charges
and the second counter API, but prepaid static blocks can cross either source
boundary. Static instructions physically outside the kernel can be prepaid
inside its interval, or vice versa. The interval is therefore not pure CPU or an
exact source-operator count. Physical diagnostic stores and reply reads occur
after it; their API/page charges are outside it. No no-op subtraction is used.

Two bounded 65,537-byte profiles match the unprofiled complete totals exactly
and reconcile with zero unexplained instructions. API copy totals comprise
53 static + 3,344,787 API + 480,000 heap-page = 3,824,840. Rust copy totals comprise
153 static + 65,537 dynamic bulk + 3,278,750 API + 640,000 heap-page = 3,984,440.
The API profile explicitly charges argument copy 500+length, reply append
500+50*length, two counters 400, argument-size 500 and reply 500. The Rust profile
has the same reply/counter/size costs, no argument-copy API and one
memory.copy length charge. These prices describe this pinned runtime. Profile
page origins identify API destination writes and Rust source/destination traffic;
the diagnostic's origins are separate native faults. No unavailable origin was
assigned to an object by nearest-address inference.

## Findings

4095/4096/4097-byte aligned transfers have identical region sets; ordinary byte
work rises smoothly. A 4-KiB boundary is not a new native heap tracking region.
65,536→65,537 bytes crosses the destination into its second region. API complete
cost rises by 160,051 (160,000 page charge plus 51 byte-work instructions); Rust
cost rises by 240,051 because its second source region also needs an 80,000 access.
Shifted one/two-byte copies reproduce those boundary charges at fixed addresses.

Zeroing the entire 131,072-byte buffer before returning one byte costs 613,170
complete instructions versus 322,104 for just the initialized prefix. It adds a
second destination dirty region and substantial byte work. At a 65,537-byte reply,
both policies already touch the same two destination regions, but clearing all
capacity still costs 65,530 more complete instructions. Equal page counts do not
imply equal operation costs.

The extra Rust source access is included rather than hidden. Host argument
bytes are not preexisting guest heap bytes, so the result does not prove that
replacing an API copy by Rust copy is an application-level improvement. Nor does
it establish SIMD/native memcpy behavior, arbitrary overlap, allocating buffers,
queries/composite calls, maximum message sizes, cache policy or full RRT behavior.

## Exact repeated-call table

All values below are constant across each selected first and all 32 repeated
physical calls. Counter0 is the first and last-of-32 interval as described above.
Full page charges include the common diagnostic region. Addresses are fixed
within the single exact artifact.

| Method | Bytes | Destination offset | Complete instructions | Counter0 interval | Full page instructions | Accessed / dirty regions |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| api_copy | 0 | 0 | 162,453 | 700 | 160,000 | 1 / 1 |
| rust_copy | 0 | 0 | 161,950 | 228 | 160,000 | 1 / 1 |
| api_copy | 1 | 0 | 322,504 | 160,701 | 320,000 | 2 / 2 |
| rust_copy | 1 | 0 | 402,104 | 240,332 | 400,000 | 3 / 2 |
| api_copy | 4,095 | 0 | 531,298 | 164,795 | 320,000 | 2 / 2 |
| rust_copy | 4,095 | 0 | 610,898 | 244,426 | 400,000 | 3 / 2 |
| api_copy | 4,096 | 0 | 531,349 | 164,796 | 320,000 | 2 / 2 |
| rust_copy | 4,096 | 0 | 610,949 | 244,427 | 400,000 | 3 / 2 |
| api_copy | 4,097 | 0 | 531,400 | 164,797 | 320,000 | 2 / 2 |
| rust_copy | 4,097 | 0 | 611,000 | 244,428 | 400,000 | 3 / 2 |
| api_copy | 65,535 | 0 | 3,664,738 | 226,235 | 320,000 | 2 / 2 |
| rust_copy | 65,535 | 0 | 3,744,338 | 305,866 | 400,000 | 3 / 2 |
| api_copy | 65,536 | 0 | 3,664,789 | 226,236 | 320,000 | 2 / 2 |
| rust_copy | 65,536 | 0 | 3,744,389 | 305,867 | 400,000 | 3 / 2 |
| api_copy | 65,537 | 0 | 3,824,840 | 386,237 | 480,000 | 3 / 3 |
| rust_copy | 65,537 | 0 | 3,984,440 | 545,868 | 640,000 | 5 / 3 |
| zero_prefix | 1 | 0 | 322,104 | 160,332 | 320,000 | 2 / 2 |
| zero_capacity | 1 | 0 | 613,170 | 451,272 | 480,000 | 3 / 3 |
| zero_prefix | 65,537 | 0 | 3,824,440 | 385,868 | 480,000 | 3 / 3 |
| zero_capacity | 65,537 | 0 | 3,889,970 | 451,272 | 480,000 | 3 / 3 |
| api_copy_cross | 1 | 65,535 | 322,504 | 160,701 | 320,000 | 2 / 2 |
| rust_copy_cross | 1 | 65,535 | 402,104 | 240,332 | 400,000 | 3 / 2 |
| api_copy_cross | 2 | 65,535 | 482,555 | 320,702 | 480,000 | 3 / 3 |
| rust_copy_cross | 2 | 65,535 | 642,155 | 480,333 | 640,000 | 5 / 3 |
