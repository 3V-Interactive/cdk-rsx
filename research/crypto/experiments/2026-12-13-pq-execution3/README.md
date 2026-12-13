# Short field-power runs for protocol 7 guest openings

13 December 2026

At 100 distinct claims the verifier used **17.67% less Wasmtime fuel for
leanSPHINCS and 18.33% less for leanXMSS** with caller-provided storage.
The pinned guest took 1.73% more fuel to prepare. Two ordinary openings
covered the extra preparation in this test. Each recursive proof required
two openings. These figures describe a freestanding wasm32 diagnostic.
Installed IC instruction, page and latency measurements require a separate
run of the canister.

## Which products changed

The [earlier installed profile](../2026-12-13-pq-proof2/README.md#what-changed)
attributed 145,443,680 instructions to bytecode evaluation on wasm64.
The [scratch experiment](../2026-12-13-scratch-proof/README.md) already
grouped gathers in fours. This change works on the words multiplying
those sums in both the allocating and scratch paths.

The [prepared program](../../../../benches/crypto/lean-vm/execution/src/prepared.rs)
still groups equal words in each block of 32,768 positions. Two identities
in characteristic two remove work from every opening.

* The low-coordinate weights sum to one. Each expansion replaces a weight
  `v` by `v + v*r` and `v*r`. In a block with no zero words, preparation
  omits the most frequent group. The verifier obtains its weight by adding
  all the other group weights to one. A block containing zeros keeps the
  previous rule of omitting only the zeros.
* In the base field, `x^64 = x^4 + x^3 + x + 1`. Preparation links a word
  to the nearest remaining word below it by 1 through 16 powers of `x`.
  It finds these predecessors in the existing block index by dividing by
  `x` one step at a time. Every predecessor has at most one incoming link
  because a nearer successor intervenes. The generator's order exceeds
  the maximum 32,768 × 16 steps in a block. Reading from each run's head
  therefore visits every retained group once. For adjacent coefficients
  `w*x^k` and `w` with weight sums `a` and `b`, the contribution is
  `w * (x^k*a + b)`. Horner evaluation applies the shift to both limbs.
  At most 16 bits spill, so one fold by the modulus tail suffices.
  Each run finishes with the previous carry-less product and block reduction.

Counting the actual guest's little-endian words by block gave 2,311,447
nonzero positions and 117,337 groups. The 32 omitted groups removed
448,244 position gathers. Of 117,305 remaining groups, 101,122 shift to
the next term, including 77,217 one-bit shifts. This leaves 16,183 run
ends plus 32 recovered terms, or 16,215 full word products per opening.
Other programs can have fewer links and still pay for predecessor searches.

The caller supplies the same 524,288-byte aligned opening table. The
program stores no proof results. The IV, instruction predicate, claim
and proof limits, checked execution walk, proof exhaustion and independent
deferred check stay in place. Proving is confined to the native fixture.

## Matched wasm32 diagnostics

The [driver](../../../../benches/crypto/lean-vm/execution/diagnostics/fuel.py)
builds the [test exports](../../../../benches/crypto/lean-vm/execution/diagnostics/probe.rs)
in a fresh workspace for each scheme and revision. Each module embeds
the same public inputs as its counterpart, has no imports and prepares
once. Wasmtime 51.0.0 resets fuel before each export. The scratch call
allocates and initializes dirty storage inside that export. This excludes
the IC platform's loan and cleanup. The allocating call uses the original
allocating equality kernel. Both calls run complete verification.

| Scheme | Call | Grouped fuel | Run fuel | Change |
| --- | --- | ---: | ---: | ---: |
| Both | Prepare | 6,573,993,516 | 6,687,966,585 | +1.73% |
| leanSPHINCS | Allocating N100 | 370,640,547 | 304,568,008 | −17.83% |
| leanSPHINCS | Scratch N1 | 319,163,977 | 258,021,775 | −19.16% |
| leanSPHINCS | Scratch N100 | 346,148,983 | 285,001,217 | −17.67% |
| leanSPHINCS | Scratch recursive | 481,547,415 | 359,382,446 | −25.37% |
| leanSPHINCS | Scratch false deferred value | 319,206,325 | 258,075,823 | −19.15% |
| leanXMSS | Allocating N100 | 357,956,914 | 291,916,020 | −18.45% |
| leanXMSS | Scratch N1 | 318,985,071 | 257,848,466 | −19.17% |
| leanXMSS | Scratch N100 | 333,465,350 | 272,349,229 | −18.33% |
| leanXMSS | Scratch recursive | 481,153,497 | 358,983,289 | −25.39% |
| leanXMSS | Scratch false deferred value | 318,546,868 | 257,405,686 | −19.19% |

Both modes accepted N1, the two-child aggregate, N100 and N1 again.
They rejected a false deferred value, an eight-byte proof and the one-claim
proof paired with two expected claims. The existing Node wasm32 smoke test
also passed for both schemes. No elapsed-time claim follows from fuel.

## Native checks and memory

All 23 execution and five verifier release tests passed. The three
[differential tests](../../../../benches/crypto/lean-vm/execution/src/lib.rs)
also passed in debug. The new comparison with the unmodified upstream
bytecode evaluator uses shuffled runs with gaps of 1 through 17, high-bit
spill, zero positions, an omitted frequent term, non-Boolean points and
individual position selectors. Both callers agree byte for byte with the
original evaluator. Clippy reported the existing upstream eight-argument
sumcheck and the verifier build dependency consumed through Cargo metadata.

The stable native fixture checked source signatures, then verified each
aggregate with both implementations for 1, 2 and 100 distinct claims and
a real recursive proof of two children per scheme. Its mutation, false
deferred value and recovery checks passed. The control and candidate
leanSPHINCS fixture runs reproduced the guest, N1 and N2 claims and proofs,
recursive proof and false deferred proof byte for byte.

The [native allocation probe](../../../../benches/crypto/lean-vm/verifier/examples/allocations.rs)
measured 73,813,966 versus 72,919,062 peak additional bytes for preparation.
Retained requests went from 6,508,478 to 5,613,526 bytes. Verification
allocation counts and peak requests matched at each size and retained
zero bytes. At N100, peak requests were 1,743,484 bytes for leanSPHINCS
and 1,702,836 for leanXMSS. These are native requested layouts excluding
allocator overhead, stack and immutable inputs.

## Sources and reproduction

Unified control `3f616c6422059e05eef9dd518101f0fe7043ce38`, verifier
candidate `87cb2c192dbeb1b477bcfcf72a9d5c3d7e53e064`. Both have SDK tree
`403f2c30bf8870655307a093b44fc59f5519ad1b`. Neither diagnostic links any
SDK crate. Rust 1.101.0-nightly `7df81381d027710708209f36b98d11b1c88f8d2e`,
Python 3.12.16 and Node 24.22.3. Upstream leanVM
`05d8a464e96ee79132fdfc3ca9323ea6b427f76f` and the
[benchmark contract](../../../../benches/crypto/lean-vm/README.md#contract)
remain fixed.

| Input | SHA-256 |
| --- | --- |
| Benchmark lock | `48e333bb0867f480db7fc42ab0e7c4f681c2d988f5890283233b4082776f30be` |
| Compressed guest | `4590075d54413fe234086185771cad73976c53798abd22a913aec1053f0ed8c1` |
| leanSPHINCS N100 proof | `f491b6ec0e6c39a5c4ebefeee954844b0d1f947bb79bf0f6c7052d03600fc7c7` |
| leanXMSS N100 proof | `8e471d4d1cadba0f163e14ac218b8a48529c48a0f5df80ee00fd1400febb3078` |

Follow the [benchmark setup](../../../../benches/crypto/lean-vm/README.md#reproduce-from-the-repository-root)
for the pinned compiler, fresh `D`, public corpora, offline dependencies and
native candidate executable `F`. Use the same diagnostic driver against both
workspace paths. Set `CONTROL` and `CANDIDATE` to the corresponding absolute
`benches/crypto/lean-vm` directories.

```bash
python3 -m pip install --target "$D/py" wasmtime==51.0.0
cargo test --manifest-path "$CANDIDATE/Cargo.toml" --locked --offline --release \
  -p lean-vm-execution -p lean-vm-verifier
"$F" benches/crypto/cases/src/lean_sphincs/distinct.bin "$D/sp" 2 1 2 100 --diagnostics
"$F" --scheme xmss "$D/xmss.bin" "$D/xm" 2 1 2 100 --diagnostics
for inputs in "$D/sp" "$D/xm"; do
  bash "$CANDIDATE/test-wasm32.sh" "$inputs"
  for bench in "$CONTROL" "$CANDIDATE"; do
    PYTHONPATH="$D/py" python3 benches/crypto/lean-vm/execution/diagnostics/fuel.py \
      "$bench" "$inputs"
    cargo run --target-dir "$(mktemp -d "$D/alloc.XXXXXXXX")" \
      --manifest-path "$bench/Cargo.toml" --locked --offline --release \
      -p lean-vm-verifier --example allocations -- "$inputs" 1 2 100
  done
done
```
