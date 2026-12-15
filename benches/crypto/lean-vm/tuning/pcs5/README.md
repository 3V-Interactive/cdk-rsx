# Private leanVM PCS experiment

Apply [candidate.patch](candidate.patch) at the root of
[leanEthereum/leanVM 05d8a464](https://github.com/leanEthereum/leanVM/tree/05d8a464e96ee79132fdfc3ca9323ea6b427f76f).
Both patches contain context from that revision under the
[upstream MIT license](../../LICENSE-leanVM-MIT), copyright 2026 leanEthereum.
Keep that notice and the original source headers, including the credits to
[flock-core](https://github.com/succinctlabs/flock), copyright 2026 Bain
Capital Crypto, LP and Ron Rothblum, with modifications copyright 2026
Succinct Labs, Benedikt Bunz and William Wang. These private experiments
change only the native experimental prover's PCS crate.

The first patch retains a whole, aligned base codeword on the measured
AVX2 path below the original retention limit. It groups butterflies by
contiguous slab and uses smaller reusable projection tiles. It leaves
the protocol, field operations, padding, Merkle bytes and proof checks
unchanged. The extra space before the first codeword row is outside the
transform and excluded when reading openings.

[diagnostic.patch](diagnostic.patch) applies to either arm separately.
Use it only for single-request-at-a-time Linux x86-64 diagnostics with
the System allocator. It emits process CPU, allocation totals and
per-thread timings to stderr. Keep it out of throughput builds.

## Reproduce the screen

Run from the unified repository root. Supply the verified guest as
`G` and 1,500 checked records per scheme as `X` (XMSS) and `H` (SPHINCS).
Use the same files for every arm. See the [fixture](../../fixture/README.md)
for record formats, heap settings and the native build. Choose four
physical cores on one machine. Keep control and candidate on that host.
The pinned source checkout `U` below is read only.

```bash
set -euo pipefail
mkdir -p tmp
D=$(mktemp -d "$PWD/tmp/pcs5.XXXXXXXX")
export TMPDIR="$D/temp" CARGO_TARGET_DIR="$D/target" CARGO_BUILD_JOBS=4
mkdir "$TMPDIR"
source tools/env.sh
B="$PWD/benches/crypto/lean-vm"
P="$B/tuning/pcs5"
export RUSTFLAGS='-C target-cpu=native'
cargo fetch --manifest-path "$B/Cargo.toml" --locked
U=$(echo "$CARGO_HOME"/git/checkouts/leanvm-*/05d8a46)
rev=05d8a464e96ee79132fdfc3ca9323ea6b427f76f
test "$(git -C "$U" rev-parse HEAD)" = "$rev"
build_pcs_worker() {
  local name=$1 manifest="$B/Cargo.toml"
  shift
  if (( $# )); then
    python3 "$B/tuning/overlay.py" "$U" "$D/$name" "$@"
    manifest="$D/$name/worker/Cargo.toml"
  fi
  cargo build --manifest-path "$manifest" --release --locked --offline \
    -p lean-vm-fixture --features fast-prover
  cp "$CARGO_TARGET_DIR/$CARGO_BUILD_TARGET/release/lean-vm-fixture" "$D/$name.bin"
}
build_pcs_worker control
build_pcs_worker candidate "$P/candidate.patch"
build_pcs_worker profile "$P/diagnostic.patch"
build_pcs_worker measured "$P/candidate.patch" "$P/diagnostic.patch"

screen_pcs() {
  local name=$1 scheme=$2 corpus=$3
  shift 3
  taskset -c 0-3 python3 -B "$P/screen.py" "$G" "$scheme" "$corpus" \
    "$D/control.bin" "$D/candidate.bin" "$@" >"$D/$name.jsonl"
}
probe=(--profiles "$D/profile.bin" "$D/measured.bin" --retain-heap)
screen_pcs n256 xmss "$X" "${probe[@]}" --counts 256
screen_pcs xall xmss "$X" "${probe[@]}" --pairs 1 --counts 281 282 400 100 32 500 32
screen_pcs xlow xmss "$X" "${probe[@]}" --pairs 1 --low-memory --counts 256 281 282 400 500
screen_pcs stateless sphincs "$H" "${probe[@]}" --pairs 1 --counts 32 100
screen_pcs default xmss "$X" --pairs 1 --counts 256 281 282
screen_pcs detail xmss "$X" "${probe[@]}" --counts 256
```

[screen.py](screen.py) runs two resident workers at a time and sends one
job at a time. It compares all canonical claims, proof bytes, VM cycles,
memory and table heights. It checks each diagnostic proof against the
ordinary proof, then compares every level's root across both diagnostic
workers. Pair −1 warms each worker. The rest alternate order by input
and reverse it on the next pass. Three nonoverlapping 500-record sets
supply prefixes, so different sizes and repeats reuse signed data. Every
call generates a fresh proof. A successful run exits zero and ends with
`complete=true` after both pipes close cleanly. The clocks and memory
counters require Linux. Time includes the client for elapsed measurements
and excludes it for child CPU. Keep the output in ignored scratch.

For an isolated cache budget comparison, build a second diagnostic
candidate in the disposable tree only. This changes the planner's L2
budget from 1 MiB to 512 KiB without touching its L3 budget.

```bash
sed -i 's/L2_WORDS: usize = 1 << 17;/L2_WORDS: usize = 1 << 16;/' \
  "$D/measured/upstream/crates/experimental_prover/pcs/src/ntt/plan.rs"
cargo build --manifest-path "$D/measured/worker/Cargo.toml" --release --locked \
  --offline -p lean-vm-fixture --features fast-prover
cp "$CARGO_TARGET_DIR/$CARGO_BUILD_TARGET/release/lean-vm-fixture" "$D/tile.bin"
screen_pcs tiles xmss "$X" --profiles "$D/measured.bin" "$D/tile.bin" \
  --retain-heap --pairs 1 --counts 256
```

Run the pinned PCS tests, including the scalar reference and all three
retention options, on a separate disposable archive with the candidate
alone. Keep the allocator instrumentation out of this build.

```bash
mkdir "$D/tests"
git -C "$U" archive "$rev" | tar -xf - -C "$D/tests"
(cd "$D/tests" && GIT_CEILING_DIRECTORIES="$D" git apply -p1 --whitespace=error "$P/candidate.patch")
for cpu in native x86-64; do
  CARGO_TARGET_DIR="$D/tests-$cpu" RUSTFLAGS="-C target-cpu=$cpu" \
    taskset -c 0-3 cargo test --release --locked --manifest-path "$D/tests/Cargo.toml" \
    -p experimental_pcs --lib -- --test-threads=1
done
python3 -B "$B/fixture/check_worker.py" "$D/candidate.bin" "$G" "$H" "$X"
head -c 9830 "$X" >"$D/five.bin"
"$D/candidate.bin" --prover fast --scheme xmss --guest "$G" \
  "$D/five.bin" "$D/negative" 4 1 --diagnostics
if "$D/candidate.bin" --prover fast --guest "$D/five.bin" --worker-indexed 2 \
  </dev/null >"$D/wrong.out" 2>"$D/wrong.log"; then
  exit 1
fi
test ! -s "$D/wrong.out"
grep 'guest does not match' "$D/wrong.log"
```

See the [measurements and limitations](../../../../../research/crypto/experiments/2026-12-13-pq-pcs5/README.md)
for input identities, sample counts and results.
