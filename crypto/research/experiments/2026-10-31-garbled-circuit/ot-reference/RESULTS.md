# OT reference results — 31 October 2026

Native C++ and standalone Wasm32-WASI behavior pass. The Rust Wasm64 IC OT lane
remains blocked; these results contain **no IC instructions, cycles or page
fees**. The [profile and remaining gaps](../README.md) explain that boundary.

The measured standalone module is 5,186,076 bytes, SHA-256
`a47b57b288b9473d6ccdf9372e904e996f5492b42d5f5c5b422d5a184433f685`.
Its [retained gzip](gc-ot-probe.wasm.gz) has SHA-256
`3acd0516358a00f7106d2e28447594564069a58c7dff3864e150595baccc046b`.
Decompress before running; gzip bytes are separate from module identity.
The [source/toolchain manifest](toolchain-and-fixture.json) pins fixture sources,
portable BLAKE3 C files, patches, backend/dependency commits, compiler and runtime.

| Standalone process | Wasmtime fuel, each of three samples | Transport bytes | Final linear-memory pages |
| --- | ---: | ---: | ---: |
| No-op control | 24,988 | 0 | 35 |
| 128 real uniform base OTs | 1,428,860,180 | 4,236 | 35 |
| 8 chosen messages, including fresh base OTs | 1,449,215,057 | 14,225 | 36 |
| 80 chosen messages, including fresh base OTs | 1,454,553,118 | 17,553 | 36 |
| 800 chosen messages, including fresh base OTs | 1,488,124,455 | 45,721 | 37 |
| 8,000 chosen messages, including fresh base OTs | 1,847,012,823 | 333,465 | 52 |

Each sample uses the same artifact and a fresh engine/store/instance. Samples
0, 1 and 2 have identical fuel, output rows and final page capacity in every
cell. There is no control subtraction, averaging across different work, fuel
operator customization, or conversion from fuel to IC instructions. Sender and
receiver execute together; every machine row correctly uses `party="both"`.
Fuel covers the complete process: fixture derivation, real base OT, extension,
all prescribed checks and padding, chosen conversion, result checking, output
serialization and cleanup. These are no network-latency measurements.

Transport counts are actual coproto byte counters summed over both directions,
including its framing. Each chosen cell contains 4,236 base-OT transport bytes.
Both 16-byte messages per OT are masked in the upstream chosen-message
conversion. Reported logical counts exclude the backend's sacrificed/padded
OTs, whose actual totals are 128, 256, 896 and 8,064.

Each 64 KiB page is whole Wasm linear-memory capacity, including a declared
2 MiB stack, static data and heap. Initial capacity is 35 pages; maximum is
2,048 pages (128 MiB). The final 52-page capacity at N=8,000 is 3,407,872 bytes.
It is not live heap, allocator peak, native RSS or charged IC pages.

The [flat machine rows](isolated-rows.jsonl) contain all 18 isolated samples,
raw-receipt paths, artifact/source identities, explicit fuel units and null IC
cost fields. They can be regenerated with [the normalizer](../summarize_receipts.py).
Initial samples are under [wasmtime](wasmtime/); two additional samples are
under [repeats](repeats/). Every directory retains stdout, stderr and the complete
runtime receipt, including the exact 15 WASI imports and runtime policy.
No native crypto or random-generator imports exist.

The full correctness fixture passes two additional rejection tests and four
selected unmodified upstream tests, followed by all four chosen-message sizes.
Its whole-suite 7,598,804,743 fuel value belongs only to that diagnostic suite;
it is not a per-operation or isolated OT cost. See its
[complete receipt](wasmtime/full/receipt.json) and
[every checked output row](wasmtime/full/stdout.jsonl).
The [native result](native-results.jsonl) passes the same ten named rows.

Fresh clone/patch/build runs using `build_reference.py` also pass natively and
in Wasm32-WASI. Their separate
[native](reproduction-native-build-receipt.json) and
[Wasm](reproduction-wasi-build-receipt.json) artifact identities differ because
backend source paths embedded in diagnostic strings differ. Their command
ledgers preserve the exact build inputs. The fresh Wasm fixture's
[full behavior receipt](reproduction-wasi-execution/receipt.json) passes all ten
rows; it is not substituted into the isolated matrix above.

The [failed attempts](failed-attempts/) retain the original standard-header and
narrowing compilation failures, the unrelated upstream Waterfall test-target
failure, and the extra commitment fixture's initial hardcoded-size error.
The latter sent 64 setup bytes although the backend's 20-byte commitment
requires 52; it is corrected to use `RandomOracle::HashSize`, and the final
native/Wasm runs verify the intended bad-decommitment rejection.
The [Wasm64 compiler failure](wasm64-build.log) and
[primary paper retrieval evidence](paper-retrieval-findings.json) remain open
integration/security blockers. A successful portable behavior fixture does not
close those gaps or establish a cryptographic audit.
