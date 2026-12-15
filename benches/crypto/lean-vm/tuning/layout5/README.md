# Measure leanVM padding on the native worker

The two patches apply to the experimental prover in
[leanVM 05d8a464](https://github.com/leanEthereum/leanVM/tree/05d8a464e96ee79132fdfc3ca9323ea6b427f76f/crates/experimental_prover)
under its [MIT notice](../../LICENSE-leanVM-MIT). Both leave the guest,
verifiers, protocol and wire bytes alone.

* [candidate.patch](candidate.patch) shares equality weights across the
  columns of one table during their final multilinear evaluation. Each
  complete block of identical padding has low weights summing to one.
  Sum the high weights of those blocks once, then multiply by one padding
  value per column. This handles nonzero KECCAK output padding. The final
  mixed block still uses every element. The patch leaves the committed
  stack, transforms and every challenge in place.
* [diagnostic.patch](diagnostic.patch) adds an actual witness and NTT
  report to the experimental CPU path. Use this only for the isolated
  diagnostic replay with one proof at a time per process. Its counters
  span thread-pool tasks. Keep it out of release measurements and other
  PCS experiments.
* The fixture's [layout-report feature](../../fixture/src/layout.rs)
  checks all eight serialized header scalars against the execution
  statistics and fixed rate. It derives dimensions from the pinned
  verifier, checks the last occupied word against the actual placed
  count and predicts the fast encoder's row widths. It also tracks
  requested live bytes during aggregation. This feature works with the
  unmodified upstream too. The diagnostic patch supplies the independent
  observations for [curve.py](curve.py).

## Run the comparison

Use Linux with glibc, Python 3.12+, the [worker setup](../../fixture/README.md)
and one private Cargo target. Start with a fresh ignored directory `D`
and source `tools/env.sh` as in the worker setup. Set `U` to a local
leanVM clone containing the pin, `G` to the authenticated guest transport
and `X` to a 13-key XMSS corpus with at least 1,500 complete records.
Use the same signed file for all arms. The driver takes the first three
disjoint 500-row sets and rejects any repeated key/leaf or key/message.
Choose four physical cores for `CPUS`. Each worker and the driver inherit
that affinity. The workers take turns. Clear allocator overrides first.

```bash
B=benches/crypto/lean-vm
L="$B/tuning/layout5"
CPUS=12-15
python3 -B -m unittest discover -s "$L"
build_layout_worker() {
    local arm=$1 features=$2
    shift 2
    python3 -B "$B/tuning/overlay.py" "$U" "$D/$arm" "$@"
    RUSTFLAGS='-C target-cpu=native' cargo build --release --locked --offline \
        --manifest-path "$D/$arm/worker/Cargo.toml" -p lean-vm-fixture --features "$features"
    cp "$CARGO_TARGET_DIR/$CARGO_BUILD_TARGET/release/lean-vm-fixture" "$D/$arm/fixture"
}
build_layout_worker control fast-prover
build_layout_worker candidate fast-prover "$L/candidate.patch"
build_layout_worker report layout-report "$L/candidate.patch" "$L/diagnostic.patch"
build_layout_worker phase_control phase-report
build_layout_worker phase_candidate phase-report "$L/candidate.patch"
(
    ulimit -v 16777216
    taskset -c "$CPUS" python3 -B "$L/curve.py" "$D"/{control,candidate,report}/fixture \
        "$G" "$X" "$D/curve"
    taskset -c "$CPUS" python3 -B "$L/curve.py" "$D"/{control,candidate,report}/fixture \
        "$G" "$X" "$D/set-boundary" --pair 96
    taskset -c "$CPUS" python3 -B "$L/phases.py" "$D"/{control,phase_control,phase_candidate}/fixture \
        "$G" "$X" "$D/phases"
)
```

The [overlay](../overlay.py) stages each build from the pinned revision
with `git apply -p1`. Its working copies, logs and outputs are disposable.
Run the added dense-reference test in a disposable upstream checkout
at the same pin with the candidate applied, using
`cargo test --release --locked -p experimental_lean_vm_core`.

## Read the results

The driver measures a whole warm job from just before the client's
`prove` call through checking its reply. Linux's process CPU clock
includes the worker's helper threads. Elapsed time includes the client
and the pipes. Each request independently checks source signatures,
constructs a fresh proof and passes both native verification paths.
The client reconstructs the exact claims and compares every claims/proof
pair byte for byte with the first result for that signed prefix. This
includes changed arm order, repeated jobs and diagnostic replays.

* In `curve.json`, filter out `warmup`. For each adjacent probe, the order
  within each process is lower, higher, higher, lower. The first worker
  changes on every job. The separate diagnostic worker replays one of
  each distinct signed prefix. No diagnostic timing enters the curve.
* The `report` records carry the six actual and padded heights in
  XOR, MUL, SET, DEREF, JUMP, KECCAK order. `placed` counts witness words
  before final lane rounding. `words` counts the allocated stack's F64s.
  Each entry in `levels` gives positions, F64s per encoded row and encoded
  bytes. Each corresponding `ntt` entry comes from the actual transform
  plan used to open that level. `retained` counts stored codeword payload
  bytes and `opened` counts the rows read for leaf groups in bytes.
  `recomputed` sums output bytes across the fused butterfly sweeps that
  rebuild selected blocks. A row can contribute once per sweep. This
  excludes hash work, copies, cache traffic and unvisited blocks.
* `peak_extra` subtracts the starting live byte count from the peak
  requested Rust heap during `aggregate`, across all threads. The inputs
  and prepared guest are already live at entry. Allocator overhead, stacks,
  RSS and cgroup charges are separate quantities.
* [phases.py](phases.py) compares both profiled binaries against the
  ordinary control and writes fresh `LEANVM_PHASES` sidecars. In
  `phases.json`, `evaluation` is the inclusive
  `Prove / Prove constraints / Constraint evals` span, already counted
  in `prove`. Use these intervals for attribution only.
