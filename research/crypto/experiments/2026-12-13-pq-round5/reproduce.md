# Reproduce the native worker and IC measurements

Start at the repository root. Use Linux x86-64 with cgroup v2, one logical
CPU per physical core, systemd user scopes and Python 3.11 or later. These
commands assume Bash. Use new target and output directories. Allow for
multi-gigabyte inputs and source archives. The benchmark checks only test
keys. Never use these deterministic signers with real messages.

## Make the workers

Generate the [six signed files](../2026-12-13-pq-inputs5/README.md) with
the supplied checker. Set `I` to their directory and `LEANVM` to a clean
local clone containing `05d8a464e96ee79132fdfc3ca9323ea6b427f76f`.
Use the [fixture guide](../../../../benches/crypto/lean-vm/fixture/README.md)
for the guest and the stable-only control. The ordinary executable built
from the repository has no patches. [overlay.py](../../../../benches/crypto/lean-vm/tuning/overlay.py)
creates a private native workspace, checks the changed package set and writes
the ordered patch hashes. Neither verification path comes from a patch.
Keep the diagnostic patches in the individual experiments separate.

```bash
set -euo pipefail
mkdir -p tmp
D=$(mktemp -d "$PWD/tmp/lean-r5.XXXXXXXX")
export TMPDIR="$D/temp" CARGO_TARGET_DIR="$D/native" CARGO_BUILD_JOBS=6
mkdir "$TMPDIR"
source tools/env.sh
unset GLIBC_TUNABLES MALLOC_CONF LD_PRELOAD
B=benches/crypto/lean-vm
T=$B/tuning
M=$B/Cargo.toml
A=$T/pcs5/candidate.patch
K=$T/keccak5/candidate.patch
C=$T/layout5/candidate.patch
cargo fetch --manifest-path "$M" --locked
build_native() {
    local manifest=$1 name=$2 feature=$3
    RUSTFLAGS='-C target-cpu=native' cargo build -p lean-vm-fixture \
      --manifest-path "$manifest" --release --features "$feature" --locked --offline
    cp "$CARGO_TARGET_DIR/$CARGO_BUILD_TARGET/release/lean-vm-fixture" "$D/$name"
    sha256sum "$D/$name"
}
build_overlay() {
    local name=$1 feature=$2
    shift 2
    python3 -B "$T/overlay.py" "$LEANVM" "$D/$name-src" "$@"
    build_native "$D/$name-src/worker/Cargo.toml" "$name" "$feature"
}
build_native "$M" r4 fast-prover
build_overlay empty fast-prover
build_overlay A fast-prover "$A"
build_overlay B fast-prover "$K"
build_overlay C fast-prover "$C"
build_overlay AB fast-prover "$A" "$K"
build_overlay ABC fast-prover "$A" "$K" "$C"
build_overlay T0 phase-report
build_overlay TABC phase-report "$A" "$K" "$C"
"$D/r4" --prover fast benches/crypto/cases/src/lean_sphincs/distinct.bin \
  "$D/first" 8 1
G=$D/first/guest.deflate
sha256sum "$G"
mkdir "$D/inputs"
head -c 2949000 "$I/xmss-screen.bin" > "$D/inputs/xmss-mixed"
cp "$I/sphincs-screen.bin" "$D/inputs/lean-mixed"
for backend in fast stable; do
    python3 -B "$B/fixture/check_worker.py" "$D/ABC" "$G" \
      "$D/inputs/lean-mixed" "$D/inputs/xmss-mixed" --prover "$backend"
done
taskset -c 24-27 python3 -B "$T/phases.py" "$G" "$D/inputs/xmss-mixed" \
  "$D/inputs/lean-mixed" --ordinary "$D/r4" --ordinary "$D/ABC" \
  --profiled "$D/TABC" --profiled "$D/T0" > "$D/phases.jsonl"
```

The profiled executable writes per-job spans to the `LEANVM_PHASES` sidecar
selected by the driver. Diagnostics are outside the protocol. Successful
ordinary and instrumented responses must have identical claims, proof,
cycles, memory log and six heights. Compare all four outputs before using
the diagnostic run. A separate rejection control started `--worker-indexed 2`
with just the first 10,000 compressed guest bytes and required failure
before a ready frame.

## Offer signed records on a fixed clock

Follow the [pool guide](../../../../benches/crypto/lean-vm/tuning/pool5.md)
for accounting definitions. Use freshly recorded SHA-256 pins, one per
worker. Worker paths, build timings and linker ordering can affect digests.
Choose topology masks appropriate to the host. A time window includes
the scheduled arrivals. The sink finishes the last complete group and
drains in order. This example uses the three independent files. The
qualification overlapped separate scopes on disjoint masks. Run them
sequentially to reduce shared-host interference and label that difference.

```bash
pool_run() {
    local mask=$1 arm=$2 corpus=$3 report=$4
    shift 4
    systemd-run --user --scope --quiet -p MemoryMax=10240M -p MemorySwapMax=0 -- \
      taskset -c "$mask" python3 -B "$T/pool.py" "$D/$arm" "$G" "$corpus" \
      --scheme xmss --budget-mib 10240 "$@" > "$report"
}
mkdir "$D/long" "$D/load"
fixed=(--policy retain --size 256 --processes 2 --threads 4 --warmup 4)
PIN=$(sha256sum "$D/ABC" | cut -d' ' -f1)
corpora=()
for i in 1 2 3; do
    case "$i" in 1) mask=16-23 ;; 2) mask=0-7 ;; 3) mask=8-15 ;; esac
    f="$I/xmss-trial-$i.bin"
    corpora+=(--corpus "$f")
    pool_run "$mask" ABC "$f" "$D/long/$i.json" "${fixed[@]}" --rate 875 --seconds 600
done
python3 -B "$T/compare_pool.py" --disjoint "${corpora[@]}" \
  --arm ABC "$PIN" "$D/long" > "$D/long.csv"
f="$I/xmss-overload.bin"
pool_run 24-31 ABC "$f" "$D/load/overload.json" "${fixed[@]}" \
  --rate 1200 --seconds 70 --offset 0
pool_run 24-31 ABC "$f" "$D/load/reduced.json" "${fixed[@]}" \
  --rate 420 --seconds 90 --offset 90000
pool_run 0-15 ABC "$f" "$D/load/wide.json" --policy retain --size 256 \
  --processes 4 --threads 4 --warmup 4 --rate 875 --seconds 45 --offset 140000
python3 -B "$T/compare_pool.py" --disjoint --corpus "$f" \
  --arm ABC "$PIN" "$D/load" > "$D/load.csv"
```

For the wider control, copy only `wide.json` into an ABC comparison
directory. Repeat that last 16-core command with the stock and AB
executables in separate matching directories. Use `--disjoint --corpus`
and an `--arm` for each of the three workers. Only the ABC run belongs
to the independent load series.

For the matched short trials use `xmss-screen.bin`, offset zero, one
warm-up group per process and `--groups` instead of `--seconds`. Keep
one directory per arm. Use the same comparison filenames and settings
for each pair. The two rounds use baseline, candidate, candidate, baseline
order with separate processes. The [tables](screen.md) give the shapes.
Use `--size burst --groups 2 --bursts 4` for each memory pulse run.
Reserve `--disjoint` for independent work. The short trials intentionally
replay the same records across settings. Use one `--arm NAME PIN DIRECTORY`
per worker when comparing them.

## Replay changing claims on the IC

The [direct](../../../../benches/crypto/pq/README.md) and
[proof](../../../../benches/crypto/lean-vm/README.md) builds must use
the same profiler and independently fresh installations. Set `POCKET_IC_BIN`
to the [delta-capable binary](ic.md#artifact-identity). Use the pinned
toolchain, `--archive-sources --debug-artifacts --offline --locked` and
the indicated target. Keep the native target directory separate.
Only the direct canister needs `--features simd128-ntt,scratch-bench`.

```bash
export CARGO_TARGET_DIR="$D/ic-target" CDK_RSX_BENCH_TMPDIR="$D/temp"
unset LD_LIBRARY_PATH
Q=benches/crypto/pq
for bits in 64 32; do
    target=wasm$bits-unknown-unknown
    for route in direct vm; do
        flags=()
        if [[ $route == direct ]]; then
            manifest=benches/crypto/Cargo.toml
            pkg=cdk-rsx-crypto-pq-bench
            app=pq
            flags=(--features simd128-ntt,scratch-bench)
        else
            manifest=$M
            pkg=lean-vm-bench
            app=lean-vm-bench
        fi
        cargo fetch --manifest-path "$manifest" --locked
        cargo fetch --manifest-path "$manifest" --locked --target "$target" \
          -Zbuild-std=std,panic_abort
        cargo tree --locked --offline --manifest-path "$manifest" -p "$pkg" \
          --target "$target" -e normal "${flags[@]}" > "$D/$route$bits-tree.txt"
        if grep -E 'experimental_|stable_lean_vm_core|lean-vm-fixture|aggregation v' \
          "$D/$route$bits-tree.txt"; then exit 1; fi
        python3 cdk-rsx/tools/build-app.py --manifest-path "$manifest" \
          --package "$pkg" --name "$app" --out-dir "$D/$route$bits" \
          --wasm-target "$target" "${flags[@]}" --archive-sources \
          --debug-artifacts --offline --locked
    done
done
for scheme in xmss sphincs; do
    case "$scheme" in
      xmss) file=xmss; stride=1966; sizes=100,256,281,282,400,500 ;;
      sphincs) file=lean; stride=5718; sizes=32,100 ;;
    esac
    raw="$D/inputs/$file-mixed"
    for i in 0 1 2; do
        dd if="$raw" of="$D/$scheme-$i.bin" bs="$stride" count=500 \
          skip=$((500*i)) status=none
        extra=()
        if ((i==0)); then extra=(1 --diagnostics); fi
        for arm in ABC r4; do
            prefix="$D/$arm-$scheme-$i"
            GLIBC_TUNABLES=glibc.malloc.mmap_max=0:glibc.malloc.trim_threshold=4294967295:glibc.malloc.arena_max=1 \
              "$D/$arm" --scheme "$scheme" --prover fast --guest "$G" \
              "$D/$scheme-$i.bin" "$prefix" 2 $(tr , ' ' <<< "$sizes") "${extra[@]}"
            cp "$D/$scheme-$i.bin" "$prefix/corpus.bin"
        done
        diff -qr "$D/r4-$scheme-$i" "$D/ABC-$scheme-$i"
    done
    for bits in 64 32; do
        direct="$D/results-direct$bits-$scheme"
        proof="$D/results-vm$bits-$scheme"
        CDK_RSX_WIRE_RUNTIME="$D/direct$bits/pq.wire.runtime.mjs" \
          node "$Q/scratch.mjs" --artifact "$D/direct$bits" --bits "$bits" \
          --corpora "$D/inputs" --pocket-ic "$POCKET_IC_BIN" --out "$direct" \
          --scheme "lean-$scheme" --modes ordinary,clean --population mixed \
          --history off --rotate-by 500 --rounds 8 --batches "$sizes" --plain
        prefix="$D/ABC-$scheme-0"
        common=(--artifact "$D/vm$bits" --fixtures "$prefix" \
          --corpus "$prefix/corpus.bin" --scheme "$scheme" --mode clean \
          --scoped --delta --pocket-ic "$POCKET_IC_BIN")
        variants=(--variant "$D/ABC-$scheme-1" --variant "$D/ABC-$scheme-2" \
          --batches "$sizes" --rounds 3)
        bun "$B/run.mjs" "${common[@]}" "${variants[@]}" --out "$proof"
        bun "$B/run.mjs" "${common[@]}" "${variants[@]}" --out "$proof-plain" --ordinary
        bun "$B/run.mjs" "${common[@]}" --batches 1,100 --diagnostics --out "$proof-diag"
        for run in "$proof" "$proof-plain" "$proof-diag"; do
            node "$B/compare.mjs" --single "$run"
        done
        node "$Q/windows.mjs" "$direct" "$proof" "$raw" > "$D/join-$bits-$scheme.json"
    done
done
```

Keep the native comparison directories until checking the input digests
in each proof run against both workers. Require equal requests, verdicts
and reports in the traced and ordinary proof runs. Compare the raw input,
canonical claim and both request digests by family, count and sample
across widths. A matching claim set alone cannot identify the prover.

## Native build identities

We used Rust nightly-2026-10-15
(`7df81381d027710708209f36b98d11b1c88f8d2e`), thin LTO, one codegen
unit, native target CPU, glibc 2.42 and Linux x86-64 on a Threadripper
PRO 3975WX. The host selected AVX2 and PCLMULQDQ. It lacks GFNI.
The SDK tree was `c04f1ad3c68a7be6cc2bbe52d04f77f4b46c0f3a`.
The [IC receipts](ic.md#artifact-identity) describe the two installed
applications and their SDK inputs separately.

The harness started at `8609de51f62194a95dd942ca7ee6b914d57503b6`.
The ABC and T0 fixture sources matched
`b122f8b8c31f0f18d3db8ad0e54e87341645ca62`. C used the starting fixture.
The later fixture at `6e16fc082d957ea5258fc0b44a81f0bb5f551b29`
also contains the disabled-by-default layout probe. The ordered ABC
patch digests are recorded in the individual experiments. The staged
ABC lock SHA-256 was
`157c45d3feb2aeca8564d13bca748a09d99afab3a30f912e2377b0195260bd78`.
No application or SDK patches were required. Use a fresh matched comparison
when rebuilding. These identities describe the tested binaries.

| Worker or input | SHA-256 |
| --- | --- |
| Compressed protocol 7 guest | `4590075d54413fe234086185771cad73976c53798abd22a913aec1053f0ed8c1` |
| Stock fast worker | `98932bc2e78af379e273586df0462e3a4d87b4d9dfb22fe2ea5e0950d0499d23` |
| Unpatched overlay | `a736d3454a96f685c3c0814f4c8610409885c48b385894a4f49b7cdaf1d60475` |
| A | `8e7d2b196e571a5a8db16ef8a66c19272715c372ba2d7035aa76c44814f1b479` |
| B | `f0d84f0549cba7a8770eac93c81a447a2ce24920e08383bbae9ca409fdd79796` |
| C | `9fe0dda4b8199fce25971caada462b544f6aea0d34439dd1554bbb56e71e1a15` |
| AB | `dae66e12e40b66e1d4dded9d0bbbd647c20188c523da611ab64890164e2bf0e3` |
| ABC | `54483dc7ec04d561099ea98ef5f0df9bc4d2d0813222de9c0239f2cd48f8e0b0` |
| T0, diagnostic control | `960e0ed34ba4c553b52f8f57235b876266e45061cd0ea7a334ab3de007fd6c13` |
| TABC, diagnostic candidate | `95e4cbc52720f4607c4b802fca063c38e8bcd2f77224298f3ecfc1e88d3f39b6` |
