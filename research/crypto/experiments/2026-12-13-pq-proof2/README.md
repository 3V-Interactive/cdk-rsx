# Faster leanVM verification and leanXMSS proofs on PocketIC

The **wasm64 leanSPHINCS N100 update used 35.05% fewer instructions**
on the same proof and expected claims. Preparing the same guest took
69.52% fewer instructions and committed 1,505 instead of 3,554 heap pages.
At N100, leanXMSS verified in 371,305,608 instructions with a 170,943-byte
request. Both schemes passed through 500 distinct claims on both widths.
Verification still requires heap allocations. N100 leanSPHINCS verification
increased peak native scratch requests by 253,952 bytes.

This is a local, experimental proof verifier. The unchanged protocol 7 guest
checks signatures. The caller must independently choose its expected key and
message pairs. An aggregate cannot authorize those keys, prove the original
ordering or multiplicities, or establish that a leanXMSS leaf was used only
once. The [original trust assumptions](../2026-12-13-pq-leanvm/README.md#work-and-trust-boundary)
still apply. Independent review of the specialized verifier remains open.

## Matched control

The [reproduction guide](../../../../benches/crypto/lean-vm/README.md) describes
the private workspace. Both source revisions built canonical typed roots with
`--debug-artifacts --archive-sources`. Bun 1.3.13 could load the full archive
that exceeded Node 24's string limit in the first round. Both used the same
factory checks, generated Wire client and @dfinity/pic 0.16.1. The host
verified the installed module hash, rebuilt claims from the raw corpus and
compared the exact bytes with the prover's output.

Each fresh instance ran a no-op, rejected the wrong guest and a premature
verification, prepared once, then verified N1 and N100. The ordinary rows
below exclude detailed instruction profiling. The two-child recursive call
followed diagnostics and another valid N1. Each row is a single committed
update with one physical attempt, complete memory ranges and zero dirty stable
pages. The configured application subnet used normal instruction limits and
deterministic time slicing. Host times are single traced calls on a shared
machine and include emulator overhead. The body counter is internal to the
endpoint. Whole-message instructions include page charges and Wire work.
Accessed and dirty columns count 64 KiB heap regions.

| Width | Build | Update | Body | Whole | Page charge | Accessed | Dirty | Host ms |
| ---: | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64 | Control | Prepare | 23034934637 | 23045803926 | 527600000 | 3298 | 3297 | 5976.5 |
| 64 | Candidate | Prepare | 7014252298 | 7025119080 | 193680000 | 1211 | 1210 | 1445.9 |
| 64 | Control | N1 | 520949719 | 522895950 | 28400000 | 300 | 55 | 136.3 |
| 64 | Candidate | N1 | 354611163 | 356554560 | 19760000 | 198 | 49 | 125.3 |
| 64 | Control | N100 | 590264165 | 592771283 | 29040000 | 304 | 59 | 152.6 |
| 64 | Candidate | N100 | 382669159 | 385014285 | 20400000 | 202 | 53 | 124.0 |
| 64 | Control | Recursive | 796494177 | 798479421 | 28720000 | 302 | 57 | 165.2 |
| 64 | Candidate | Recursive | 539674747 | 541658139 | 19920000 | 199 | 50 | 122.0 |
| 32 | Control | Prepare | 20543154234 | 20553942686 | 527520000 | 3297 | 3297 | 3822.1 |
| 32 | Candidate | Prepare | 6860751253 | 6871536799 | 193600000 | 1210 | 1210 | 1438.0 |
| 32 | Control | N1 | 488331176 | 490195989 | 25920000 | 274 | 50 | 112.0 |
| 32 | Candidate | N1 | 341556572 | 343419496 | 18960000 | 193 | 44 | 104.8 |
| 32 | Control | N100 | 551340123 | 553766124 | 26640000 | 278 | 55 | 123.3 |
| 32 | Candidate | N100 | 368655508 | 370918782 | 19440000 | 196 | 47 | 104.8 |
| 32 | Control | Recursive | 746764241 | 748667902 | 26160000 | 275 | 52 | 139.7 |
| 32 | Candidate | Recursive | 517204552 | 519106584 | 19120000 | 194 | 45 | 116.4 |

Preparing and verifying N100 leanSPHINCS once costs 7,410,133,365
instructions and 1,709,976 request bytes on the candidate wasm64 instance.
The analogous leanXMSS sweep calls cost 7,396,424,688 instructions and
1,677,064 bytes. These sums omit installation and the separate prover.
The 1,506,121-byte preparation request remains a material cost for low reuse.

## What changed

The [execution build](../../../../benches/crypto/lean-vm/execution/build.rs)
checks the locked git source and one SHA3-256 over all verifier source files
and the Keccak test model before substituting the permutation and bytecode
representation. It also exposes the existing low-product helper inside the
crate. The native oracle and aggregation prover keep the unmodified upstream
verifier. The execution walk, shape and instruction predicates, transcript
rules, Merkle paths, WHIR checks, proof exhaustion and deferred claim binding
are unchanged. No cached proof, verdict, transcript or statement is used.

* Direct raw DEFLATE inflation into aligned words saves a 64 MiB staging
  buffer. The transport length and SHA3 pin still precede inflation. The
  candidate checks exact input and output consumption and hashes the tag and
  every little-endian word into the original Keccak IV without materializing
  another 64 MiB preimage.
* The [new grouping](../../../../benches/crypto/lean-vm/execution/src/prepared.rs)
  stores flat position lists for each distinct nonzero word per block. A
  temporary open-addressed index has at most 32,768 members in 65,536 slots.
  Zero words contribute zero. Increasing the split from 14 to 15 low
  variables reduces the guest's group count from 149,616 to 117,337.
  Every group still contributes its weight sum times its field element.
  Linearity over GF(2) permits reversing the accumulated high halves and
  reducing the two product limbs once per block. Independent evaluation of
  the final deferred value uses the same prepared program.
* The RustCrypto permutation already used for claims replaces the execution
  verifier's indexed Keccak-f loop. All 24 rounds remain. The fixed guest,
  transcript padding and Keccak-256 domain are unchanged.

Separate matched N100 wasm64 instruction profiles reconciled exactly. Each
cost two instructions more than its preceding ordinary N100 row. No dropped
executions or instructions, ledger adjustment, unexplained charges, page
truncation or module origin truncation occurred. Physical stacks truncated
on both. The SDK symbolizer resolved 484 of 512 queried control boundaries
and 488 of 518 candidate boundaries to archived lines in the top 200 blocks.
The physical functions below include compiler inlining. A block boundary
does not assign its full charge to a source line.

| N100 profile | Control | Candidate |
| --- | ---: | ---: |
| Whole update | 592771285 | 385014287 |
| Static instructions | 536517354 | 360789603 |
| Dynamic instructions | 27006626 | 3617379 |
| API | 207305 | 207305 |
| Heap regions | 29040000 | 20400000 |
| Bytecode::evaluate | 209348977 | 145443680 |
| Permutations, combined | 192940111 | 49551121 |
| Field clmul | 81817043 | 81489107 |
| Scaled::mul | 7094272 | 14077696 |
| eq_kernel | 3525487 | 4864111 |

Function totals overlap the static and dynamic ledger categories.
The control permutation total combines upstream `keccak_f` (192,279,567)
and RustCrypto `keccak_p` (660,544). The candidate shares one `keccak_p`.
The larger equality table increases scaling work, offsetting part of the
savings. The next largest measured target after evaluation is the remaining
carry-less multiplication work.

### Preparing the guest

Separate wasm64 profiles reproduced the ordinary preparation totals
exactly. Use the runner with `--profile-prepare --batches 1,100` on both
artifacts without diagnostics. The control run used the original host
with profiling enabled for the preparation call. Both sent the same
1,506,121-byte Wire request with SHA-256
`653023e24fbb98f554f317e22a2564142a95d46409d8596c6a6eec21223ff085`.
Each finished in a single committed attempt, followed by successful N1
and N100 updates with the ordinary row totals.

| Preparation profile | Control | Candidate |
| --- | ---: | ---: |
| Execution slices | 12 | 4 |
| Whole update | 23045803926 | 7025119080 |
| Static instructions | 19777188286 | 6682323227 |
| Dynamic instructions | 2739506069 | 147606282 |
| API | 1509571 | 1509571 |
| Heap regions | 527600000 | 193680000 |
| Permutations, combined | 20143852843 | 5207181883 |
| Bytecode::new | 1259752269 | 801502081 |
| DEFLATE transfer | 474677442 | 474677442 |
| DEFLATE decompress_fast | 196513925 | 196513925 |

The control's `keccak_f` used 20,029,547,768 instructions and its
`keccak_p` used 114,305,075. Combined permutation charges fell by
14,936,670,960 instructions, accounting for 93.23% of the whole reduction.
Keccak still consumes 74.12% of candidate preparation. As above, physical
function totals overlap the ledger. Neither trace dropped work or needed
an adjustment. Slice, page and module origin details were complete.
Physical stacks truncated on both. The top 200 blocks yielded archived
lines at 404 of 450 control boundaries and 378 of 429 candidate boundaries.

## Distinct claims and additional populations

Each row sends all expected pairs, both counts, the zero DA flag and a
complete proof in one update. Expected claims occupy 17 + 72N bytes.
The two widths used identical Wire requests. Each scheme had its own fresh
instance per width, with distinct-key sizes submitted in the order shown.
The one-key and ten-key inputs each ran on their own fresh instance.
To reproduce the distinct-key runs, supply all listed sizes to the fixture
executable at once with `--diagnostics`. Pass the same sizes as a
comma-separated `--batches` list to the host with `--diagnostics` and the
appropriate `--scheme` setting. N100 differs
from the short two-size run by two instructions on wasm64 and one on wasm32
for leanSPHINCS. The reported totals are the measured values from each run.
The leanSPHINCS N500 corpus is 2,859,000 bytes before framing, so its
verification is a proof capacity check. Use equal signed inputs for direct
comparisons and charge preparation separately.

### leanSPHINCS

| N | Proof B | Wire B | wasm64 total | Dirty | wasm32 total | Dirty |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 163520 | 163614 | 356554560 | 49 | 343419496 | 44 |
| 8 | 158144 | 158743 | 365928998 | 49 | 352712130 | 45 |
| 16 | 180664 | 181839 | 366724282 | 49 | 353340544 | 45 |
| 32 | 181408 | 183735 | 371722220 | 50 | 358201728 | 45 |
| 33 | 180992 | 183391 | 371587912 | 50 | 358060405 | 45 |
| 36 | 182280 | 184895 | 371789619 | 50 | 358147617 | 45 |
| 52 | 190672 | 194439 | 379548294 | 51 | 365906352 | 46 |
| 56 | 192512 | 196567 | 379996961 | 51 | 366226151 | 46 |
| 60 | 192512 | 196855 | 380018988 | 51 | 366265378 | 46 |
| 62 | 192416 | 196903 | 379998491 | 51 | 366239709 | 46 |
| 64 | 198416 | 203047 | 380460942 | 52 | 366729506 | 47 |
| 66 | 198832 | 203607 | 380621056 | 52 | 366855370 | 47 |
| 68 | 198832 | 203751 | 380637820 | 52 | 366866959 | 47 |
| 70 | 198256 | 203319 | 380447861 | 52 | 366716838 | 47 |
| 72 | 199288 | 204495 | 380570970 | 52 | 366782215 | 47 |
| 76 | 199912 | 205407 | 380175594 | 52 | 366414222 | 47 |
| 80 | 195352 | 201135 | 384800496 | 52 | 370846379 | 47 |
| 85 | 196472 | 202615 | 385275821 | 52 | 371304796 | 47 |
| 91 | 196696 | 203271 | 385539189 | 53 | 371396374 | 47 |
| 92 | 197240 | 203887 | 385193023 | 53 | 371065906 | 47 |
| 93 | 198552 | 205271 | 385691403 | 53 | 371544785 | 47 |
| 96 | 197656 | 204591 | 385368502 | 53 | 371238800 | 47 |
| 100 | 196632 | 203855 | 385014287 | 53 | 370918783 | 47 |
| 104 | 197432 | 204943 | 385341952 | 53 | 371229108 | 47 |
| 128 | 198216 | 207455 | 385155909 | 53 | 371219186 | 48 |
| 256 | 205264 | 223720 | 391238068 | 54 | 376908865 | 47 |
| 320 | 209936 | 233000 | 396852971 | 54 | 382636876 | 48 |
| 360 | 212440 | 238384 | 397725143 | 54 | 383497627 | 48 |
| 500 | 215360 | 251384 | 398938527 | 54 | 384577556 | 48 |
| 100, one key | 197240 | 204463 | 385283207 | 53 | 371161951 | 47 |
| 100, ten keys | 197304 | 204527 | 385300622 | 53 | 371182339 | 47 |

### leanXMSS

| N | Proof B | Wire B | wasm64 total | Dirty | wasm32 total | Dirty |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 160480 | 160574 | 356426523 | 49 | 343357327 | 44 |
| 8 | 163648 | 164247 | 355982327 | 48 | 342841507 | 43 |
| 16 | 156384 | 157559 | 360427838 | 49 | 347157446 | 45 |
| 32 | 169584 | 171911 | 361116823 | 49 | 347971071 | 45 |
| 64 | 162024 | 166655 | 366397341 | 50 | 352986638 | 45 |
| 85 | 179304 | 185447 | 366951783 | 50 | 353341111 | 45 |
| 100 | 163720 | 170943 | 371305608 | 51 | 357661500 | 45 |
| 128 | 163720 | 172959 | 371463866 | 51 | 357846589 | 45 |
| 160 | 177016 | 188559 | 372591663 | 50 | 359109622 | 45 |
| 192 | 187600 | 201447 | 373250115 | 51 | 359720044 | 46 |
| 224 | 187440 | 203591 | 373417433 | 51 | 359738147 | 45 |
| 256 | 186096 | 204552 | 373180295 | 51 | 359644231 | 46 |
| 320 | 195048 | 218112 | 382650234 | 52 | 368814235 | 47 |
| 500 | 202432 | 238456 | 383361331 | 53 | 369235699 | 47 |

For N1 and N100 leanXMSS on wasm64, body counters were 354,489,206 and
369,346,831. Corresponding page charges were 19,760,000 and 20,080,000,
and host times 98.5 and 99.1 ms. On wasm32 the same inputs used bodies of
341,500,483 and 355,784,586, page charges of 18,960,000 and 19,120,000,
and 108.2 and 130.1 ms. No direct verification crossover follows from
these proof rows alone.

### Additional distinct-key trials

The same artifacts and corpus prefixes ran in three separate batches on
each width. Each fresh instance received a no-op, preparation, then only
the listed sizes in ascending order. For reproduction omit diagnostics
and use `--batches 65,67,69` for leanSPHINCS and two runs with
`--scheme xmss` and `--batches 86,87,88,89,90` or
`--batches 91,92,93,94,95,96,97,98,99`. Generate the corresponding proof
sizes in the same order with the two-worker fixture executable.

| Scheme | N | Proof B | Wire B | wasm64 total | Dirty | wasm32 total | Dirty |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| leanSPHINCS | 65 | 198960 | 203663 | 380667768 | 52 | 366896573 | 47 |
| leanSPHINCS | 67 | 198256 | 203103 | 380419146 | 52 | 366658260 | 47 |
| leanSPHINCS | 69 | 198064 | 203055 | 380360085 | 52 | 366604917 | 47 |
| leanXMSS | 86 | 179080 | 185295 | 366878077 | 50 | 353279568 | 45 |
| leanXMSS | 87 | 180520 | 186807 | 367395348 | 50 | 353794194 | 45 |
| leanXMSS | 88 | 179560 | 185919 | 367057870 | 50 | 353466205 | 45 |
| leanXMSS | 89 | 180936 | 187367 | 367550750 | 50 | 353978502 | 45 |
| leanXMSS | 90 | 179784 | 186287 | 367129188 | 50 | 353566083 | 45 |
| leanXMSS | 91 | 180776 | 187351 | 367499806 | 50 | 353903442 | 45 |
| leanXMSS | 92 | 179272 | 185919 | 366997072 | 50 | 353397979 | 45 |
| leanXMSS | 93 | 180296 | 187015 | 367350102 | 50 | 353745610 | 45 |
| leanXMSS | 94 | 182944 | 189735 | 367298250 | 50 | 353790202 | 45 |
| leanXMSS | 95 | 182592 | 189455 | 367166096 | 50 | 353678243 | 45 |
| leanXMSS | 96 | 182400 | 189335 | 367088183 | 50 | 353643076 | 45 |
| leanXMSS | 97 | 163528 | 170535 | 371204787 | 51 | 357582943 | 45 |
| leanXMSS | 98 | 162088 | 169167 | 370543294 | 50 | 357065234 | 45 |
| leanXMSS | 99 | 163912 | 171063 | 371375861 | 51 | 357733028 | 45 |

At N96 the leanXMSS proof request exceeded 188,736 raw record bytes by 599.
At N97 it saved 20,167 bytes against 190,702 raw bytes, while verification
instructions increased on both widths. These comparisons exclude any
framing on the raw records. The third guest table height moved from 32,760
to 32,955. Proof length need not rise monotonically with the claim count.

## Verification and negative controls

The [native corpus reader](../../../../benches/crypto/lean-vm/fixture/src/corpus.rs)
verifies individual signatures before proving. The host independently
reconstructs both count positions and strictly sorted pairs from each prefix.
For leanXMSS a record has a root then public parameter, 36 message bytes and
a 1,894-byte signature. Each N100 prefix contains 196,600 raw bytes.
The statement's five cells put message bytes 30–31 before 0–29, then 32–35.
This ordering comes from the pinned guest. It differs from leanSPHINCS.
The native verifier and separate upstream aggregate verifier accepted the
same proof bytes. Each rejected the deliberately false deferred leaf, although
upstream execution verification passed. This exercises the final check.

The locked release suite passed 27 tests including the upstream verifier's
20 tests, direct comparison with the original IV and opening for repeated,
sparse and fully distinct blocks, malformed encodings, claim order and counts,
proof limits and maximal Wire frames. The native generator rejected a final
signature byte flipped in each scheme before generating output. Mutation
diagnostics and recovery passed natively. The import-free wasm32 smoke test
also rejected the false leaf and accepted the original N1 for each scheme.

On both installed widths each scheme rejected the wrong guest, a call before
preparation, a changed key or message, duplicate claims, a proof bound to the
other scheme's count layout, an extra claim, a changed proof byte, a high
header limb, an appended word and the false deferred evaluation. The next
valid call succeeded. For leanXMSS the false leaf cost 355,971,863 on wasm64
and 342,915,290 on wasm32. A real two-child leanXMSS aggregate exercised a
nonzero deferred point. The 181,904-byte proof occupied a 182,071-byte
request, cost 541,254,277 and 518,716,228 instructions, and dirtied 50 and
45 heap regions respectively.

## Prover and allocation observations

Two native workers including the dispatcher, native CPU code generation,
16 GiB virtual limit. The leanXMSS N500 sweep's N100 and N500 proofs took
2.694 and 10.633 seconds. The sweep used the original verifier with in-place
inflation and ran through the recursive controls. Peak process RSS was
1,101,228 KiB. A separate final-build run on each N100 prefix with arguments
`2 1 100 --diagnostics` reproduced both guest streams, the N1 and N100
proofs, the recursive proofs and false leaves byte for byte. Its leanXMSS
N100 proof took 3.039 seconds and leanSPHINCS N100 took 16.642 seconds.
The original leanSPHINCS controls reuse [the recorded corpus and proof
bytes](../2026-12-13-pq-leanvm/README.md#identities) with fresh installs.
Additional prefixes used the pinned prover.

One cold-prover trial per scheme used two workers, a separate process and an
already prepared wasm64 canister. It checked the exact N100 claims and proof
against the controls before submitting the fresh result. The leanXMSS process
took 6.595 seconds, 6.826 seconds through recording the traced update. For
leanSPHINCS it took 21.064 and 21.270 seconds respectively. These include
guest compilation, compression, source signature checks, proving, native
verification and file I/O. They exclude installation, IC guest preparation,
network finality and browser costs.

The single-threaded [allocation probe](../../../../benches/crypto/lean-vm/verifier/examples/allocations.rs)
counts requested layouts beyond the immutable inputs. These are native
observations, excluding stacks, allocator metadata and unused reserved
capacity. They do not establish an adversarial whole-heap bound.

| Operation | Allocation or reallocation calls | Peak additional B | Retained B |
| --- | ---: | ---: | ---: |
| Control prepare | 247418 | 134217737 | 11436808 |
| Candidate prepare | 1238 | 73813966 | 6508478 |
| Control leanSPHINCS N100 | 13079 | 1489532 | 0 |
| Candidate leanSPHINCS N100 | 13079 | 1743484 | 0 |
| Candidate leanSPHINCS N500 | 13346 | 1768716 | 0 |
| Candidate leanXMSS N100 | 12696 | 1702836 | 0 |
| Candidate leanXMSS N500 | 13002 | 1732836 | 0 |

## Source and artifacts

Unified control `7d4e95842fb8fe7f3340d01ced449864a58f4e53`, leanXMSS
adapter `9328cfb6f56daa24e6d8d5dc5bd5eb0337c82e8c`, measured candidate
`8f445fdb1388ed88637f2b2b3f3473b90655c1d3`. Both widths share SDK tree
`b69cb34b3b818f946834c9adb585e4d17c0f0ee3`. Across all four canonical
archives, the 1,712 SDK file records have SHA-256
`d2bc4ecc21d2bbc47edd22509468dcc18ebf396584e5d1a576a807cffdec993b`
over each repository-relative path, NUL, lowercase hex file digest and LF
in manifest order. The complete lists below include dependency and compiler
source paths. These absolute-path receipts identify this build only.

Rust 1.101.0-nightly `7df81381d027710708209f36b98d11b1c88f8d2e`,
LLVM symbolizer 21.1.8, profiling PocketIC 16.1.0.
[Upstream leanVM](https://github.com/leanEthereum/leanVM/tree/05d8a464e96ee79132fdfc3ca9323ea6b427f76f)
`05d8a464e96ee79132fdfc3ca9323ea6b427f76f`, tree
`712b90727f961ee91ad3ad863d6ba1a968a8de03`, MIT or Apache-2.0.
The leanXMSS corpus used the direct benchmark's independent pruned-key
generator from `2f4f56cfadbd8fb8c9d9a9fcdd3cbddc43ce0bae`.
The original IV is
`1d8646addbf2baab0d24fb9d57c00f3fa6b7637038b5e52c5902873b6a6cbc9a`.

| Object | SHA-256 |
| --- | --- |
| Frozen profiler | `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6` |
| Control source list, 22,532 files | `1010b472247258659d668d6034db56a35dddb6b3594c39c56c1f2b1014a70aa8` |
| Candidate source list, 22,537 files | `6cd05cd434d35341dfcaf7eb5dcdf264fb73c3c727102291bb3df2fb66fe98f3` |
| Control wasm64, 476851 B | `e2485eceafd11965101deff74c07f4accc73bc7a58f193504dba39803a1bc5cb` |
| Control wasm32, 446263 B | `a5ee549200dda3d57c26f6f0ea9f54493e05ade483dbe8362479d40cf5d5ad19` |
| Candidate wasm64, 464410 B | `9ef42fc66342f998407ef7ed3552f051c3075654ebadb475c368533892ecad58` |
| Candidate wasm32, 434982 B | `25ab732706bc3b910c0115c855a1f8bdd5a7bb06158837a4fede446dc6fb6c7b` |
| Candidate lock | `7d764756bd1abe613fe1f5e50fe6583ded4ed93a94e84a5a06c5488dc3cdb31a` |
| Final fixture executable | `50c5b0c9f9b949170e200cd253266ffafbd019e6681d83b69f45d93e10bfc5ea` |
| Pinned DEFLATE | `4590075d54413fe234086185771cad73976c53798abd22a913aec1053f0ed8c1` |
| leanSPHINCS N100 raw | `358a3f16f74e3307623e8974caa83a2e8cf466d78cb6b6014b90109d6e8b1b34` |
| leanSPHINCS N100 proof | `f491b6ec0e6c39a5c4ebefeee954844b0d1f947bb79bf0f6c7052d03600fc7c7` |
| leanXMSS N500 raw | `5051dddcff7ff10c55b1bf30ae88ff5c730a62220929bd0b1733b6c38f1961ff` |
| leanXMSS N100 raw | `825ca90514199f41ce5b5a08111d897d71ceb8284146a2ecdc09d0ce8bf63a43` |
| leanXMSS N100 claims | `e20a87a5b4f17de04d2f57189008dafb78bf27687b4e1ab23c292fdbd43f881d` |
| leanXMSS N1 proof | `3feafda657ee8bc0d81c5bb49f6b0828bd57886ec08028d94e39508f7a6ff851` |
| leanXMSS N100 proof | `8e471d4d1cadba0f163e14ac218b8a48529c48a0f5df80ee00fd1400febb3078` |
| leanXMSS N500 proof | `748518c222959b8a184575e0e974cefbaba2f441f5f471ec6a41e1debf33e7e5` |
| leanXMSS recursive proof | `27029d64ffbd24625ade1f23dac3113c320e9ea4ee70cf1f3a89df99eb2b8e6b` |
| leanXMSS false-evaluation proof | `522163aa0fef08270a2c7e0b48aacba69d2d32c0a3e51368351cda4f5a0da47b` |
