# IC Wire 0.34.10 on 20 installed application updates

On 15 December 2026 the candidate used **1,260 fewer replicated instructions
in 180 calls (−0.000097%)** than main. No matched call regressed in instructions,
heap fees, cycle debit or encoded size. The five scalar-input cases (01 and
15–18) saved 10 instructions per call, the other 15 saved 6. The largest
relative saving was 0.00605% on the first increment. Generating the 1 MiB
reply accounted for 50.01% of main's instructions and saved just 90 across
nine calls.

| Calls per image | Main 0.34.0 | Candidate 0.34.10 | Δ instructions | Included page fees each | Request bytes each | Reply bytes each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| First pass, 20 | 144,231,681 | 144,231,541 | −140 | 37,920,000 | 4,956,320 | 1,413,347 |
| Steady, 160 | 1,153,877,543 | 1,153,876,423 | −1,120 | 303,360,000 | 39,651,039 | 11,306,923 |
| All, 180 | 1,298,109,224 | 1,298,107,964 | −1,260 | 341,280,000 | 44,607,359 | 12,720,270 |

## Per-method instructions

Each steady column sums eight calls. The last two columns cover all nine
calls. Page charges are included in both images' instruction counts.

| Case | First main | First candidate | Steady main | Steady candidate | Δ all | Page fees each |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 01 Increment | 165,394 | 165,384 | 1,325,811 | 1,325,731 | −90 | 1,440,000 |
| 02 Transfer | 166,558 | 166,552 | 1,338,290 | 1,338,242 | −54 | 1,440,000 |
| 03 Digest XOR | 175,744 | 175,738 | 1,406,710 | 1,406,662 | −54 | 1,440,000 |
| 04 UTF-8 echo | 328,593 | 328,587 | 2,629,756 | 2,629,708 | −54 | 2,880,000 |
| 05 8 KiB text scan | 438,879 | 438,873 | 3,511,142 | 3,511,094 | −54 | 2,880,000 |
| 06 32 KiB scan | 1,010,625 | 1,010,619 | 8,085,868 | 8,085,820 | −54 | 5,760,000 |
| 07 1 MiB scan | 17,153,489 | 17,153,483 | 137,228,395 | 137,228,347 | −54 | 50,400,000 |
| 08 1 MiB reject | 7,706,314 | 7,706,308 | 61,653,695 | 61,653,647 | −54 | 50,400,000 |
| 09 256 B prefix of 1 MiB | 7,710,031 | 7,710,025 | 61,680,786 | 61,680,738 | −54 | 50,400,000 |
| 10 4 KiB middle slice | 5,951,956 | 5,951,950 | 47,616,131 | 47,616,083 | −54 | 38,880,000 |
| 11 Profile read | 2,565,130 | 2,565,124 | 20,520,930 | 20,520,882 | −54 | 17,280,000 |
| 12 Profile reject | 2,488,406 | 2,488,400 | 19,907,248 | 19,907,200 | −54 | 17,280,000 |
| 13 512 packed rows | 837,600 | 837,594 | 6,701,338 | 6,701,290 | −54 | 5,760,000 |
| 14 4,096 rows rejected | 1,391,157 | 1,391,151 | 11,132,439 | 11,132,391 | −54 | 10,080,000 |
| 15 32 B reply | 328,143 | 328,133 | 2,625,918 | 2,625,838 | −90 | 2,880,000 |
| 16 4 KiB text reply | 662,713 | 662,703 | 5,302,462 | 5,302,382 | −90 | 2,880,000 |
| 17 64 KiB reply | 4,967,407 | 4,967,397 | 39,740,014 | 39,739,934 | −90 | 7,200,000 |
| 18 1 MiB reply | 72,129,248 | 72,129,238 | 577,034,742 | 577,034,662 | −90 | 50,400,000 |
| 19 32 KiB echo | 2,388,683 | 2,388,677 | 19,110,222 | 19,110,174 | −54 | 5,760,000 |
| 20 256 KiB echo | 15,665,611 | 15,665,605 | 125,325,646 | 125,325,598 | −54 | 15,840,000 |

## Matched work and checks

Two fresh empty-root [Wire canisters](../../benches/protocols/tripwire-20/CONTRACT.md)
shared one local PocketIC application subnet with deterministic time slicing
and normal limits. Each ran one excluded `case01(73) → 74`. The
[standard schedule](../../benches/protocols/tripwire-20/run.mjs) ran all 20
methods once, then eight consecutive calls per method on each image, alternating
which image ran first by case and repetition. Shared types could already be warm.
Each generated runtime round-tripped its own requests. Every reply matched the
[host oracle](../../benches/protocols/tripwire-20/oracles.mjs) in full, including
all blob bytes and 28 expected business refusals per image. All 180 request
pairs and all 180 reply pairs matched byte for byte.

Management status verified the installed hashes immediately after installation
and after the schedule. An independent audit of all 360 raw traces checked
distinct ingress IDs, module hashes, one committed slice and reply per call,
instruction and page counters, cycle balances and totals. No retries, drops,
truncation, inspections or queries entered the measurements. The complete
updates include decoding, application work, encoding, reply and cleanup.
Installation, management calls, host work and scheduler overhead are excluded.

The accessed and dirty heap ranges matched in every pair. Each image incurred
2,133 accessed and 2,133 dirty regions at 80,000 instructions each. All traces
showed 481 Wasm pages of 64 KiB and zero stable pages. Status confirmed
31,522,816 bytes of Wasm capacity on both images at both checks. Total IC
`memory_size` was 31,829,791 versus 31,829,295 bytes. These figures measure
capacity and accounting, without measuring live allocations or host RSS.
Cycle debit was 92,973,398,448 versus 92,973,395,928. Median host time around
the traced update was 99.24 versus 99.57 ms for the 180 calls. This single
local run cannot establish a latency or throughput change.

Only the lockfile changed in the fixture. The 20 generated method shapes,
2 MiB request and reply caps and depth 64 matched. Allocation allowances rose
from 64 to 520 MiB and node limits from 9,437,184 to 17,825,792. The constructor
also moved from 400 KiB to 2 MiB. The largest request and reply were 1,048,591
and 1,048,580 bytes. This compares integrated SDK builds on byte-adapted
payloads and ordinary DTOs. It does not isolate a library change or qualify
full-frame integer lists, upgrades or Heavy16.

## Build identities

Both builds used `nightly-2026-10-15`, rustc `7df81381d027710708209f36b98d11b1c88f8d2e`,
wasm64, opt-level 3, thin LTO, one codegen unit and panic abort. All 1,769
archived inputs per build matched Git blobs. Both crate archives matched
both locks and their VCS metadata matched the SDK provenance. SDK closure
SHA-256 covers 1,751 manifest-ordered entries per image, serialized as compact
JSON arrays of `[SDK-relative path, bytes, sha256]`. Digests below are SHA-256
except for Git identities.

| Identity | Main 0.34.0 | Candidate 0.34.10 |
| --- | --- | --- |
| Unified commit | `681509cfe05a2225d54faf76f2b869cf74f29173` | `1898a0490ab56e7f64f3f0d880fffb73e80bb72c` |
| SDK Git tree | `e40802183890d07770c64e4d576d0962686612ea` | `72d9fc830c9bf1c990f5c3f6e2045e87d29b0c15` |
| IC Wire and derive Git commit | `6f88ba11c33385f3ab51ea866a30425798d7e94e` | `d8f36bf8a8e6a8fb0366db060241bc2816767d28` |
| SDK closure | `69b2031d30bd58ce5c94c94cdda18bfdf0b80f7c5fa667f78523db06bd66c3ea` | `0b99e98c6f4945174fc5ef3a87cd0909cc19e9114b512e34321643ec36611750` |
| Build manifest | `cf1471ceab627c4e84c10aebf82a0f5b4d28e97b2059f10fc0aaeaa2f0ee6219` | `db0538cf51f5899a4c04fb554a042e8621af1c813c1e1c931b2bbb3c77729fb0` |
| Prepared Wasm (273,680 / 273,101 bytes) | `4fbe453c57adde987a339edb40a40954c86b8152f810158a11ba2a369805d921` | `fbc2760a63ed0386f240d1f697ab637ae6a0a75f1cbb325be0907819fc10baf7` |
| Raw Wasm (310,076 / 309,417 bytes) | `06ec336d83a4d2730d491d5e2fac4f536efde0f78252e660c229d3658b66ecf8` | `322c0fb5d88444f85eef0ec7a94d42ba4f40c35b55ed50e1d7b3ae3e0584f24d` |
| Wire schema | `dcbc5771d0a2b352319150a4506252c3d8e1326a4bbc303d6cbcf334d5b942ef` | `c567de23cf7e07a33d820a2b3c862fc3cdeb71d26567cd9b2fbbce94574fd9db` |

The [comparison runner](../../benches/protocols/tripwire-20/compare-wire.mjs)
and procedure came from `0c032073254dba027d98538a1d6f543706b5c58a` with
installed status and distinct canister checks added. The aggregate digest
also appears in that experiment's initial 0.37.3 report. The fresh manifests,
installed hashes and paired traces identify this run.

| Run identity | SHA-256 |
| --- | --- |
| Comparison runner | `88adbd5fc02346957507b9022ec7eeec3cd92e955019b750ffb8b3683df8afec` |
| Inputs and artifact identities | `d1149e156daa7a79b069368b6975c613743b881031b5b13d6a576418a8d578e1` |
| Paired rows with raw trace hashes | `7c8968639a15370b3949fe11412bcf32406f08e51dbb25f682ef098e8b0e170d` |
| Aggregate result | `0018bae744f6de22a471bc849eba733625f71304826f4cdb8bb2471bc0e668fa` |

## Reproduce

Use two clean local clones at the commits above, each with the
[pinned compiler](../../docs/building.md) and its own absolute scratch directory
`job`. Copy the seed registry cache and index into each private Cargo home.
Run the following separately in each clone, keeping artifacts at their original
paths. Use CPUs 18–22 and 50–54 for both builds and the comparison.

```bash
unset LD_LIBRARY_PATH
export CARGO_HOME="$job/cargo" CARGO_TARGET_DIR="$job/target" TMPDIR="$job/temp"
export CARGO_BUILD_JOBS=5 RAYON_NUM_THREADS=5
source tools/env.sh
app=benches/protocols/tripwire-20/Cargo.toml
cargo fetch --manifest-path "$app" --locked
cargo fetch --manifest-path cdk-rsx/Cargo.toml --locked
cargo fetch --manifest-path "$app" --locked --target wasm64-unknown-unknown -Zbuild-std=std,panic_abort
taskset -c 18-22,50-54 python3 cdk-rsx/tools/build-app.py --manifest-path "$app" \
  --features wire --name wire20 --out-dir "$job/artifact" --offline --locked --archive-sources
(cd "$job/artifact" && sha256sum -c wire20.SHA256SUMS)
node tests/pocketic/verify-build.mjs "$job/artifact/wire20.manifest.json"
```

From the runner checkout set `before` and `after` to the absolute artifact
directories, `out` to a new result path and `POCKET_IC_BIN` to PocketIC 16.1.0,
SHA-256 `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
The run used Node 24.22.3 and `@dfinity/pic` 0.16.1. The shared verifier
imports the selected default runtime. Each canister uses its own generated
constructor and method codecs.

```bash
unset LD_LIBRARY_PATH
export RAYON_NUM_THREADS=5
npm ci --ignore-scripts --prefix tests/pocketic
export CDK_RSX_WIRE_RUNTIME="$after/wire20.wire.runtime.mjs"
node --test benches/protocols/tripwire-20/oracles.test.mjs
taskset -c 18-22,50-54 node benches/protocols/tripwire-20/compare-wire.mjs \
  --before "$before/wire20.manifest.json" --after "$after/wire20.manifest.json" \
  --pocket-ic "$POCKET_IC_BIN" --out "$out"
```
