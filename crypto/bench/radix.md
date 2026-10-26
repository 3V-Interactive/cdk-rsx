# Fresh query 105 to update 100 radix certificate experiment

`radix.mjs` measures the experimental protocol described in
[query-batch-hints](../research/query-batch-hints.md). A real query independently
checks 105 distinct incoming BIP340 records with checked P/R hints. Records 100–104
have a changed message and false signature equations while retaining canonical
signature and point bytes. The query returns the exact 100 accepted full records,
rejected input indices and a canonical radix certificate. An update receives all
100 records, the proof and explicit parameters, then recomputes the statement and
checks both certificate relations. No input, point table, proof or verdict is
cached between calls.

Build a fresh artifact with `wasm-schnorr-msm-simd`, then run with a fresh result
directory and the exact qualified PocketIC executable:

```sh
node crypto/bench/radix.mjs \
  --artifact /absolute/fresh-artifact \
  --out /absolute/fresh-results \
  --pocket-ic /absolute/qualified-pocket-ic \
  --samples 3 --primary 16,128,7 --query-window 6 --screen 1 --profiles 1
```

`--help` lists all options. `--corpus PATH` reuses an archived
`schnorr-wire-v1` corpus's first 100 exact
records, including the R13 control corpus; five fresh records are appended if it
contains only 100. A new corpus uses the existing independent Noble generator at
105. Both inputs and every expected verdict are checked before starting the
server. `--corpus-only` performs this step without an artifact or server.

The host independently reconstructs every radix proof with OpenSSL SHA256 and
ChaCha20 plus Noble point arithmetic. It recomputes the ordered transcript,
full-width nonzero batch weights, standard BIP340 challenges and all 201 original
terms, then evaluates every small-digit column and its canonical XY/identity
encoding. The oracle imports no Rust/Wasm implementation. Its cache belongs only
to the host and stores one expected proof per digit width for the fixed accepted
statement. Every successful query proof, including profile replies, must match
these bytes. Oracle computation/checking stays outside the PocketIC trace and
host invocation latency; `proof-oracle.json` records its hashes, work and the
actual measured module identity.

The default run records an unmeasured noop update, three identical-population
filter-only queries, three current-control updates, and three primary trials.
The control is the unchanged `fresh_verify_schnorr` backend 6 SIMD GLV W7 with the
same exact 100 accepted records. The screen samples every b8/16/32, t128/160 and
W5/6/7 cell once. Each cell measures repeated column MSMs, four-column SIMD and
streamed four-column SIMD proof production, requires byte-identical proofs, and measures one update
for their identical request. It selects the lowest complete update instruction
count and the cheaper query producer, then takes three fresh trials of that
selection. Selection is exploratory; the final trials remain separate from the
one-sample screen. `--samples`, `--screen` and `--provers` allow smaller diagnostic
runs. `--query-window 6` uses W6 for primary, filter-only, selected and profile
queries while retaining the chosen update window, such as W7. Screen queries use
their own cell window. The runner selects the cheapest observed producer with
the chosen query window and matching digit/challenge widths. Records and proof
bytes stay identical across execution windows; each row reports `queryParams`
and `updateParams` explicitly. `--profile-kinds update` retains only the matched
update profile pair; the default profiles filter, query, update and baseline.

After selecting the best parameters, the runner installs the same artifact in a
fresh second canister and sends no query to it. An unmeasured noop precedes one
direct update carrying the host's full 100-record population and a proof from
the independent host oracle. Its complete request must match the latest selected
query-backed update byte for byte, including the archived length and hash.
`offchain-direct-update.json` records the two-call noop/update history, module
identity, separate whole/body/page costs and comparison with the selected update.
The normal session cleanup tears down both canisters. Proof construction stays
outside every IC timing window.

Every physical query uses a distinct synthetic 29-byte caller. The IC query cache
keys include the caller; arguments and record bytes stay identical across trials.
The runner requires one actual completed non-replicated query trace row, with
`not_applicable` state disposition, exact installed module hash, complete
instruction counters and complete memory details. A cached reply with no Wasm
execution fails the run. Query modification tracking is disabled by the IC:
query page access charges are real, while update dirty-write charges do not apply.
Query instructions are reported separately from replicated update instructions.

The response exposes raw filter/proof/body counters, exact independent check
counts, original/check term counts, scalar encodings, prepared affines, buckets, proof length and
caller-owned scratch bytes. Each update allocates its original 201 terms,
201+m check terms and SIMD scratch inside the call. Query proof storage is
allocated after the independent filter scratch retires. Both four-column producers
request four times the ordinary bucket count. The original producer needs up to
804 scalar/affine slots. The streamed producer shares the original prepared
affines and packs signed digit bytes: its scalar slots are
`max(N+m, ceil(4*N*ceil((b+2)/W)/33))`, where `N=2*records+1`. Its affines use
`N+m` slots. For the screened W5/W6/W7 cases both slot counts equal `N+m`.
Reported scratch is the explicit vector backing. It excludes decoded inputs,
returned records/proof, descriptors, fixed protocol column/challenge/normalization
arrays, scalar temporaries, compiler frames and allocator metadata; it is not
peak process memory. The complete trace retains all touched stack page charges.

Whole-call traces include Wire decoding/encoding, preparation, normalization,
proof point checks, temporary retirement and actual page fees. Body and phase
counters are overlapping subsets and are never subtracted from whole costs.
Local PocketIC elapsed times are archived as host diagnostics; they are not
real-time IC latency promises. Query and update cycle snapshots remain separate.

The runner also submits tampered/truncated proofs, reordered valid records,
changed messages and a well-formed invalid record to the update. Every case must
reject. Optional matched reference/profile calls retain complete block/API/page
ledgers and source attribution with separate stack completeness. All request and
response `.wire` files, the corpus, exact artifact/server/host receipts and raw
compressed traces remain in the fresh result directory. A failure preserves
completed rows and its trace instead of qualifying the missing cells.

These are measurements of a derived experimental Fiat–Shamir batch certificate.
They do not establish an unconditional 128/160-bit noninteractive security claim
or replace a cryptographic review. Host tests run without a server:

```sh
node --test crypto/bench/radix-vectors.test.mjs crypto/bench/radix-query-profile.test.mjs crypto/bench/radix-proof-oracle.test.mjs crypto/bench/radix-offchain.test.mjs
```
