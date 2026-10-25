# Workflow JSON freshness with content Cargo caches

The SDK lane established that the pinned Cargo needs both checksum freshness
and content fingerprints to reject changed Rust source with an older timestamp.
Its second canary showed that this does not extend to files read at build-script
runtime and registered only with `rerun-if-changed`. The original Takt Rust
generator used exactly that runtime-read path for workflow JSON.

## Smallest source change

`cdk_rsx_takt_generator::build` now takes the document path, its `include_str!`
source and Rust bindings. The generator consumes those included bytes directly.
Chat, the seven Fourcans workflows and the two Market workflows include their
JSON in their actual build scripts; the Fourcans helper uses paths relative to
its own Rust source file. Rust records the JSON as a compiler dependency.

The document path still names the generated output and provides ordinary Cargo
rerun tracking. No runtime file read or custom cache/fingerprint framework was
added. JSON remains the single graph definition, and generated Rust is not
hand-edited. Application workflow JSON, runtime behavior and stored types are
unchanged. The build API and its callers were updated together, without a legacy
path retaining the stale integration.

The Motoko workflow source likewise keeps JSON authoritative and invokes its
generator explicitly. This defect belongs to the Rust port's automatic Cargo
integration, rather than a language or workflow semantic difference. Making the
actual consumed JSON a compiler input is preferable to another dependency
registry or application-side hash cache: the compiler already owns the content
freshness mechanism, and no runtime work is necessary.

## Canary and regression

A tiny two-checkout canary used identical Rust source, one-byte JSON values,
old equal mtimes, and a shared target for each strategy. With both content
settings enabled, runtime reading plus `rerun-if-changed` produced `1, 1` for
inputs `1, 2`. Including that same file at compile time produced `1, 2`.
This reproduces the old failure and verifies the proposed mechanism separately
from the workflow generator.

The committed standalone regression then compiles the actual Chat, Fourcans and
Market build scripts with the real generator. Its native main functions only
read generated text, so no application runtime or canister is built. It changes
each of the ten JSON inputs individually, preserving byte length and making its
mtime sixty seconds older than the baseline. All variants share one content
target. Thirteen Cargo runs passed: three baselines and ten mutations, each
emitting the new definition version while keeping every other workflow version
unchanged. The fixture edits are confined to temporary copies of the inputs.

Run from the repository root:

```sh
source ver1/tools/env.sh
python3 rrt/crates/cdk-rsx-takt-generator/tests/build_input_freshness.py
```

The recorded thirteen Cargo runs total 18.418 seconds. The first generator
compile/run took 12.974 seconds; later runs took 0.423–0.479 seconds. These are
small native regression timings, not full application build comparisons or IC
throughput measurements. A changed workflow must now regenerate; unchanged
content remains cacheable. The included JSON belongs only to the native build
script, so this adds no parser, schema, input bytes or checking to canister
execution.

Evidence: [audit](qualification/perf-round1-json-build-inputs/audit.json),
[tiny canary results](qualification/perf-round1-json-build-inputs/tiny-canary-results.json),
[actual build-script regression receipt](qualification/perf-round1-json-build-inputs/regression-receipt.json),
and compressed logs/source fixtures in the same directory. The result qualifies
generation freshness on the pinned native toolchain with checksum/content mode.
Full application compilation and canonical Wasm qualification remain the
integration lane's subsequent gates.
