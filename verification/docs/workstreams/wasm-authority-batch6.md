# Changing Wasm observation and growth composition

Starting factory `ee1a0883eb9a471da6a64cd913e7da20d3a3c270`, SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`. This work changes no SDK source,
runtime layout or production build. It extends the earlier individual
[platform count checks](platform.md) with an evolving sequence of actual
observation and growth wrapper calls.

## Checked implementation and scope

The runner stages the complete actual `WasmBacking` implementation,
`memory_bytes` and `ensure_memory` bodies without rewriting their bytes.
Native64 compilation uses the actual profile/page constants in two explicit
contexts: Wasm32's address limit and Wasm64's address limit. These are native
model checks of both contexts, not actual execution of either Wasm target.

Each positive harness initializes its single explicit mutable primitive model
once. It then calls the actual bootstrap capacity step,
`ensure_memory(INITIAL_MEMORY)`, including initially absent memory and failed
provisioning. After successful provisioning, two separately constructed unit
`WasmBacking` handles perform interleaved growth with independently selected
failure responses. A final already-satisfied request through the first handle
must leave the world unchanged. No reset fabricates the intermediate state.

The checks establish exact results, physical/user page-count correspondence,
growth-call counts and deltas after every step. Every receiver observes the
same changing page count, including growth performed through the other handle.
A failed second grow preserves the first successful grow. The domain includes
all native `usize` request values, independently varied failures and every
initial count from zero through that profile's configured physical maximum.
Independent literal profile limits and a step-by-step count oracle supply the
expected results.

The history is a fixed sequence: bootstrap capacity plus two growth requests
and one redundant request, with arbitrary scalar inputs. Ten mandatory covers
per profile exercise empty provisioning, failed provisioning, no-op bootstrap,
successful/failed growth, both failure/success orderings, overflow rejection,
redundant requests and later observations through another receiver. This does
not establish arbitrary-length histories.

## Assumptions and deliberately open authority

The [primitive model](../../proofs/platform/kani/wasm_authority_model.rs)
explicitly supplies `memory.size`/`memory.grow` scalar semantics and a chosen
failure outcome. It contains no physical bytes, pointers or exclusive ownership
resource. These are assumed VM semantics, not a verified IC or Wasm engine.
No new trusted declaration or high-level provider constructor is introduced.

In particular, a unit `WasmBacking` value is not the entire changing world.
The two-handle witness demonstrates that its page observation depends on the
external state. It does not justify safe simultaneous mutable physical loans,
make the production authority nonduplicable or admit multiple allocating
providers. The production unsafe temporal-ownership and non-reentry conditions
remain necessary. An actual nonduplicable Wasm/world resource connected to
System API effects, live payload permissions and zero-filled pinned growth
remains open in the [foundation map](../foundation.md).

Only the capacity step of `ensure_pool` is executed. Anchor reads/writes,
bootstrap format installation, Store root callbacks, runtime recovery and raw
pointer/byte behavior are excluded. Initial page-count provisioning is not
complete physical-provider admission.

## Qualification and controls

```sh
python3 verification/tools/wasm_authority.py all
python3 -m unittest discover -s verification/tools -p test_wasm_authority.py
```

One negative asserts that an untouched unit handle retains its old page
observation after another grows memory; another falsely asserts that failed
growth committed beyond a prior successful grow. Each must fail only its
designated assertion while every other property succeeds.

The reviewed source manifest independently declares all history assertions,
required covers and primitive assertions before execution. Complete reports,
diagnostic logs, source/staged input hashes and authenticated installed-tool
identities are rechecked at consumption. Omitted/replaced obligations,
unreachable covers, unrelated failures, changed sources and dirty SDK state
fail admission. Generated reports, translations and binaries remain ignored;
only authored proof, test and runner source and these findings are retained.

The exploratory positive passed both harnesses and all twenty covers before
the final scope metadata, tests and notes were added. Frozen-source qualification
at factory `31441eff8f9be57132df26dae4a06a69e961f717` passes both positive
harnesses and all twenty mandatory covers. The stale-observation and
failed-growth controls each reject exactly
their designated assertion, with all other semantic and safety checks accepted.
The positive took 8.615 verifier seconds; the two controls took 0.203 and 0.287
seconds. These are solver times, not canister instruction measurements. No
production defect was found. This qualification retains its actual source
identity rather than being relabelled as the later notes commit.

All eight new runner regressions and forty shared Kani regressions pass.
Documentation checks pass 1,475 local links in 224 Markdown files; research
indexes and the complete committed-baseline whitespace check pass. SDK source
remains clean and unchanged.
