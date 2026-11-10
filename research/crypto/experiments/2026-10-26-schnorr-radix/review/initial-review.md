# Radix certificate source review, 26 October 2026

Independent read-only review of the new protocol, bounded recoder, proof carrier,
benchmark call boundaries, and local IC metering source. No Cargo/Wasm/PocketIC
build or server was run by this reviewer. This is not a formal cryptographic
audit. Final review remains required after the in-progress implementation settles.

## Carry blocker found

`scalar_bits + 1` is not a sufficient *window schedule* for this centered signed
recoder when the resulting bit count is exactly divisible by the window width.
The highest raw digit plus a carry can reach the negative half-window value and
leave a further carry unprocessed. Minimal integer example: scalar 127, declared
width 7, W4 gives digits -1,-8 and final carry 1; reconstructing those digits
loses 256. The release build only had a debug assertion for the final carry.

The following canonical original scalar is below secp256k1's order:

`fffffffffffffffffffffffffffffffdffffffffffffffffffffffffffffffff`

With every column challenge equal to `2^160-1`, its actual radix coefficients are:

| b | Coefficient | Declared bits | Window | Dropped carry |
| --- | --- | ---: | ---: | ---: |
| 8 | `1fddffffffffffffffffffffffffffffffffffffe022` | 173 | 6 | `2^174` |
| 32 | `7fffffff5fffffffffffffffffffffffffffffff80000000a` | 195 | 7 | `2^196` |

Both are within the actual strict coefficient bound. Notified root, SIMD owner
and protocol owner. The fix must reserve enough windows that the top signed
digit cannot overflow after receiving a carry; `ceil((scalar_bits+2)/W)` windows
suffices. Add direct bounded-MSM checks with these values and independent group
arithmetic, including partial windows, zero-width and full-width bounds.

The independent integer oracle passed 6,018 coefficient multiply/accumulate
cases against Python integers before finding the signed-recoder issue. The
coefficient accumulation, high-limb check and checked scalar conversion appear
correct. The recoder oracle intentionally stopped at its first failure.

## Protocol observations before final tests

The current protocol reproduces the unchanged standard challenges, full batch
weights and R/P/G signs. It binds the final ordered input transcript, protocol,
curve, parameter widths/counts and every canonical proof byte. Indexed
domain-separated SHA256 derives each t-bit challenge independently in the
random-oracle model, with zero allowed. This does not establish an unconditional
t-bit noninteractive security claim; grinding, SHA256 commitments and outer
batching assumptions remain separate.

Proof length is exact; identity slots must contain zero coordinates; finite
uncompressed decoding checks canonical x/y and the curve and accepts odd Y.
Both Horner reconstruction and the random relation are mandatory. Requested
tests cover correctly computed columns for an invalid statement and a pair of
column errors `Delta0=beta*Q, Delta1=-Q` preserving reconstruction.

## IC source evidence

`/srv/shared/ic` HEAD is `49a94778d9aff90139cadc4f9c14b98b2aae42a4`, with a
substantially dirty tree. HEAD is therefore not the exact inspected source or a
measured binary identity. Reviewed file SHA256s:

- `rs/memory_tracker/src/deterministic.rs`: `e9377f7f1585506be3bf76d33aaa38815b4fd2b0b9165249cec6cf2c096a546c`
- `rs/execution_environment/src/hypervisor.rs`: `e7f2543ef7da688ed4c7ee363e139ecde9a64cddadf7f7bbc5c33a6aca70a961`
- `rs/embedders/src/wasmtime_embedder/system_api.rs`: `8cfc7686c1aee18c052fc8eff10ed34a08644fd7ce2a243e2c43aed0f0cbe698`
- `rs/embedders/src/wasmtime_embedder.rs`: `1406d3191d26cbfe060e5c49d440b4f8b096365d989b9ff04aed6d663a66450c`
- `packages/pocket-ic/src/common/rest.rs`: `602a5492aa7ed701e2c90bd0fc12f6f096f52ac3863093b717233d11e5910b62`

Pure nonreplicated queries run through the same native tracer and instruction
profile hooks. Their expected JSON is `api_type="non replicated query"`,
`attempt.status="completed"`, `disposition.state="not_applicable"`,
`outcome="reply"`, `module_hash_kind="installed_uncompressed_sha256"`.
The complete successful `instructions` includes `page_access_instructions`.
Require one actual query row with instruction/memory availability, no dropped
or truncated evidence, matching module and a reconciled ledger on profile calls.

Pure query modification tracking is Ignore: native DMT charges one access debit
per touched 64 KiB region and no dirty debit, even on writes. With application
defaults, that is 80,000 instructions per touched region; updates additionally
charge 80,000 when dirty. `dirty_pages_tracked=false` is correct for this query,
not evidence of missing instruction accounting. Do not add hypothetical update
dirty fees to the measured query. Scheduler round work and query-graph budget
overhead are distinct categories and are not added to guest instructions.

Tracing does not bypass the replica query cache. Its key includes query source,
receiver, method and exact payload. The benchmark's proposed deterministic
unique fixed-length caller per physical query preserves identical argument
bytes while forcing execution. Archive each caller, and fail if there is no
actual native query row. Current `bench/minima/measurement.mjs` already has a
separate `groups.query`; the older native-memory helper calls queries discarded.
