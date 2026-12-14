# Keccak reduction experiment

Apply [candidate.patch](candidate.patch) with the native worker overlay, or with
`git apply -p1` from the root of a disposable copy of
[leanVM at 05d8a464](https://github.com/leanEthereum/leanVM/tree/05d8a464e96ee79132fdfc3ca9323ea6b427f76f/crates/experimental_prover/keccak_gkr).
The delta modifies the experimental prover's product buckets and carry-less
skip kernel. It leaves the verifier, guest, proof format and GFNI kernel alone.
The upstream code in this patch is used under the [MIT license](LICENSE-MIT).

## Compare layers and kernels

Run [qualify.sh](qualify.sh) from the harness root on Linux x86-64.
It creates a fresh upstream tree under ignored scratch. It never writes to the
checkout supplied as `U`. Use a private Cargo home and target and the SDK
toolchain. The upstream library tests need additional development dependencies,
including jemalloc. Populate the cache once from the locked upstream workspace.

```bash
set -euo pipefail
mkdir -p tmp
D=$(mktemp -d "$PWD/tmp/keccak5-build.XXXXXXXX")
export CARGO_HOME="$D/home" CARGO_TARGET_DIR="$D/target" TMPDIR="$D/temp"
export CARGO_BUILD_JOBS=4
source tools/env.sh
K=benches/crypto/lean-vm/tuning/keccak5
U=/path/to/leanVM
mkdir "$D/fetch"
git -C "$U" archive 05d8a464e96ee79132fdfc3ca9323ea6b427f76f | tar -xf - -C "$D/fetch"
cargo fetch --manifest-path "$D/fetch/Cargo.toml" --locked --target "$CARGO_BUILD_TARGET"
taskset -c 6-9 bash "$K/qualify.sh" "$U" layers
CARGO_PROFILE_RELEASE_LTO=off taskset -c 6-9 bash "$K/qualify.sh" "$U" probe
```

The [layer test](layers.rs) evaluates each new claim directly from the
witness using the upstream bit-by-bit oracle. It writes every claim field and
the layer transcript to fresh files and compares them across the original
native build, patched native build and patched generic x86-64 build. The last
step only type-checks a GFNI-capable target. Run on hardware with the feature
before making GFNI performance claims.

The [probe](probe.rs) is a test-only microbenchmark. It checks the complete
product and skip outputs for the same seeded layer across variants. It reports
elapsed microseconds per call, with the first pass for warm-up. `base` and
`native` use one block per task. `half` divides a payload into two 16-pack
parts, keeping the total payload bytes constant. `two` and `four` assign
two or four successive blocks per pool item. All variants keep the upstream
pool and finish short tails. Use the complete worker for end-to-end decisions.

## Compare checked workers

Build the fixture at the same harness revision in two separate native
overlays with `tuning/overlay.py`. Give the control no patch and give the
candidate only [candidate.patch](candidate.patch). Use the same
[release settings](../../fixture/README.md#start-with-one-proof) for both,
including `--features fast-prover`, `--locked` and `-C target-cpu=native`.
Adjust CPU masks for the host. Supply an authenticated guest and at least
1,500 valid records per scheme, in three disjoint windows of 500.

```bash
taskset -c 6-9 python3 -B "$K/match.py" "$CONTROL" "$CANDIDATE" "$GUEST" \
  "$XMSS" "$SPHINCS" > "$D/jobs.jsonl" 2> "$D/workers.log"
```

[match.py](match.py) runs four fresh single-worker processes in control,
candidate, candidate, control order. Each uses four threads and the retained
glibc profile. It verifies all replies against independently constructed claims
and compares every reply with the first one for that exact signed prefix.
Separate cold jobs using the JSON `cold` flag. The CPU clock covers only the
worker process. The elapsed clock also covers the client pipe exchange and
claim reconstruction. The Linux RSS high-water mark is cumulative per process.
