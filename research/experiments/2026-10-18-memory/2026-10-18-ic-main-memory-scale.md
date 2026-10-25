# IC main-memory instructions at 100 MiB, 500 MiB and 2 GiB

The same small memory operations cost exactly the same metered instructions at
all three populated sizes in this experiment. The number of memory regions
accessed within an update matters; the total previously populated extent did
not increase these operations' instruction counts.

**This is a raw generated wasm64 linear-memory diagnostic, not an ordinary Rust
function or a cdk-rsx endpoint.** It contains no Rust allocator, SDK decoder,
Store or collection. In particular, it does not establish the cost of a normal
empty Rust `#[update]` function with a large live Rust heap. That requires a
separate application fixture. No SDK memory limit or implementation changed.

## Steady-state instructions

Each cell is whole-endpoint metered instructions per actual update. The counter
is read after the reply and includes the raw argument handling, operation and
reply, plus a small observer/prepaid-basic-block tail. These are instructions,
not cycles converted into instructions. Every measurement matched exactly in
three trials at all three sizes.

| Operation | 100 MiB populated | 500 MiB populated | 2 GiB populated |
|---|---:|---:|---:|
| Empty export, no payload access | 161,558 | 161,558 | 161,558 |
| Measurement endpoint, zero payload operations | 164,535 | 164,535 | 164,535 |
| Read one word | 244,591 | 244,591 | 244,591 |
| Read the same word 32 times | 246,325 | 246,325 | 246,325 |
| Read 32 adjacent words | 246,455 | 246,455 | 246,455 |
| Read 32 distant words in one update | 2,726,869 | 2,726,869 | 2,726,869 |
| Read 32 distant words in 32 updates, each update | 244,591 | 244,591 | 244,591 |
| Read 1 MiB sequentially, 131,072 word loads | 9,308,857 | 9,308,857 | 9,308,857 |
| Write and read back one word | 324,595 | 324,595 | 324,595 |
| Write/read the same word 32 times | 326,453 | 326,453 | 326,453 |
| Write/read 32 adjacent words | 326,583 | 326,583 | 326,583 |
| Write/read 32 distant words in one update | 5,286,997 | 5,286,997 | 5,286,997 |
| Write/read 32 distant words in 32 updates, each update | 324,595 | 324,595 | 324,595 |

The empty export still writes its reply into scratch page zero. It avoids the
payload but is not a memory-free operation. Every other endpoint also uses this
scratch page; payload begins at byte 65,536, so argument/reply handling cannot
pay the payload's first-access charge before the body timer.

The inner body counters isolate the explicit payload loop after decoding and
bounds checks. Their values also match exactly across sizes and trials:

| Operation | Body instructions | Predicted payload regions per update |
|---|---:|---:|
| Zero payload operations | 293 | 0 |
| Read one word | 80,349 | 1 |
| Read the same word 32 times | 82,085 | 1 |
| Read 32 adjacent words | 82,213 | 1 |
| Read 32 distant words | 2,562,629 | 32 |
| Read 1 MiB sequentially | 9,144,613 | 16 |
| Write/read one word | 160,353 | 1 |
| Write/read the same word 32 times | 162,213 | 1 |
| Write/read 32 adjacent words | 162,341 | 1 |
| Write/read 32 distant words | 5,122,757 | 32 |

These address-derived counts are predictions at 64 KiB granularity, not fault
telemetry. The JSON's interval region count is a union across the interval:
32 distant *separate* calls have 32 regions in that union, but one payload
region per update. Tracking restarts for each execution; a preceding no-op
does not warm the next call's tracking state.

The single-read body of 80,349 and single-write body of 160,353 are consistent
with the pinned IC's 80,000-instruction first-access charge and an additional
80,000 for first dirtying. They do not indicate a scan or copy of the entire
100 MiB–2 GiB population. The sequential scan includes 131,072 actual loads
and loop/dispatch work, so it is not a measurement of only sixteen accesses.
See the [independent IC/source audit](../2026-10-18-memory-scale/ic-review.md)
for the precise accounting interpretation.

## Allocation and initialization are separate costs

The same 1,928-byte Wasm was installed for each cohort. It started with one
64 KiB scratch page, grew once, then filled every payload byte with `1` in prior
committed updates of at most 16 MiB. These costs are outside the steady-state
table; no measured payload operation grows or initializes memory.

| Populated payload | Actual main memory bytes | Grow/configure instructions | Fill update count | Total fill instructions |
|---|---:|---:|---:|---:|
| 100 MiB | 104,923,136 | 163,010 | 7 | 361,992,648 |
| 500 MiB | 524,353,536 | 163,010 | 32 | 1,809,476,798 |
| 2 GiB | 2,147,549,184 | 163,010 | 128 | 7,411,118,846 |

All canisters had zero stable-memory bytes and the actual configured
`wasm_memory_limit` was 3,221,225,472 bytes (3 GiB). Main memory did not grow
during measurements. Its extent is payload plus scratch; the module's declared
maximum is 6 GiB, which does not override the canister's configured limit.

Every fill's offset, length and committed endpoint are recorded. The runner
checks complete non-overlapping coverage, exact fill counts, and first/last
words of every chunk plus 32 spaced words. This proves initialization through
the explicit `memory.fill` coverage and verifies sampled committed contents;
it is not a full byte-by-byte readback or a claim about host resident RAM,
compression or OS cache state. Later measured writes replace selected words
with `2`, so the payload is **initially** fully nonzero, not permanently so.

## Reproduction and checks

The [standalone probe and runner](../../../bench/memory-scale/README.md) use the typed
PocketIC 16 Rust client and a generated wasm64 module. Each cohort contains
36 intervals across three trials: 222 measured updates and 36 preceding no-op
updates. There are no queries, status calls, snapshots or warmups between the
32 consecutive distant calls. Counter sum/count/last checks detect omitted
measurements. All returned checksums match a host model, each distinct written
word is queried afterward, and query observer mutations are checked to be
discarded. Cohorts ran sequentially; their canisters and instances were deleted.

Source compiled at commit `d1c1d69`; the release-mode Wasm structural test
passed. The generated Wasm SHA-256 is
`adc3a703b700a1805dc40b2330103b83092988f76f9e407deaf72f988b37d7cb`.
The PocketIC server SHA-256 is
`69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792`.
The [source receipt](../2026-10-18-memory-scale/source-receipt.json)
records compiled Rust source hashes, locked dependencies and compiler details.

Raw evidence: [100 MiB](../2026-10-18-memory-scale/results/100/result.json),
[500 MiB](../2026-10-18-memory-scale/results/500/result.json),
[2 GiB](../2026-10-18-memory-scale/results/2048/result.json), with
corresponding `population.json` files for setup and fill coverage. The compact
[summary](../2026-10-18-memory-scale/summary.json) records memory sizes
and aggregate counts. Recorded `host_elapsed_ms` includes host-side oracle and
key-selection work; it is not presented as pure IC execution latency.

This isolates the IC's main-memory working-set charges. It does not benchmark
collection algorithms, Rust allocation, normal generated endpoint wrappers,
stable memory, upgrade persistence or large-module startup costs.
