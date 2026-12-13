# Off-chain aggregate prover

Use the native executable to turn verified leanSPHINCS or leanXMSS records
into protocol 7 proofs. The IC canister [verifies](../README.md#contract)
an independently chosen claim set and the proof. Neither the compiler nor
either prover belongs in its runtime dependency tree. This experiment uses
the pinned upstream revision, inverse-rate log 2, all claims and no DA.

For fixed arrivals and independent input windows, use the
[rate and memory guide](../tuning/pool5.md). The
[native experiments](../../../../research/crypto/experiments/2026-12-13-pq-round5/reproduce.md)
stage pinned prover patches in a separate workspace and cross-check
phase reports against the ordinary executable. Neither diagnostic feature
is enabled by the release command below.

## Start with one proof

From the repository root, build on the CPU that will run the worker. A
`target-cpu=native` executable can require instructions missing on another
machine. The experimental backend requires a 64-bit native build. Omit
`--features fast-prover` for the stable-only control.

```bash
set -euo pipefail
mkdir -p tmp
D=$(mktemp -d "$PWD/tmp/prover.XXXXXXXX")
export TMPDIR="$D/temp" CARGO_TARGET_DIR="$D/target" CARGO_BUILD_JOBS=6
mkdir "$TMPDIR"
source tools/env.sh
B=benches/crypto/lean-vm
M="$B/Cargo.toml"
cargo fetch --manifest-path "$M" --locked
RUSTFLAGS='-C target-cpu=native' cargo build --manifest-path "$M" \
  -p lean-vm-fixture --release --locked --offline --features fast-prover
F="$CARGO_TARGET_DIR/$CARGO_BUILD_TARGET/release/lean-vm-fixture"
S=benches/crypto/cases/src/lean_sphincs/distinct.bin
"$F" --prover fast "$S" "$D/first" 8 1 100 --diagnostics
```

The last command checks all 100 records, proves two prefixes, rechecks
both serialized proofs using the upstream and local verifiers, and exercises
recursion and rejection. Each prefix directory contains `expected.bin` and
`proof.bin`. Treat the expected set as an assertion to check against your
own input. A remote prover cannot choose the application's expected claims.
The diagnostic `false-value.bin` must fail the final evaluation.

The last positional arguments are the number of threads (1–32, including
the dispatcher), then one or more distinct prefix sizes (1–500). Use a new
output directory every time. `--scheme xmss` selects leanXMSS. Each record
is a 36-byte public key, a 36-byte message and a signature of 5,646 bytes
for SPHINCS or 1,894 bytes for XMSS. See the [fixture generators](../README.md#reproduce-from-the-repository-root).
The executable defaults to `--prover stable` even in a build with both backends.

## Keep the worker warm

```bash
G="$D/first/guest.deflate"
python3 "$B/fixture/worker.py" "$F" sphincs "$S" --guest "$G" \
  --workers 8 --count 20 --batches 5 --check-rejection
```

The [Python client](worker.py) submits one cold job followed by disjoint
warm batches. The cold job uses the last window. It prints one JSON record
per success. Times include request creation, transport over local pipes,
signature checks, aggregation, both proof checks and comparison with
independently encoded claims. The worker logs `source_us` (signature and
uniqueness checks plus expected claims), `prove_us`, `upstream_verify_us`
and `verify_us` separately on stderr. Drain stderr or redirect it to a file
in a long-lived application.

Use `--guest` to reuse an exact compressed transport from an earlier run.
The native guest compiler still runs once. With multiple threads it can
run concurrently with transport authentication. The worker retains the
prepared guest and thread pool across jobs. It regenerates each witness
and proof, including repeated requests.

Two independent options change host memory behavior.

* The Python client's `--retain-heap` selects one glibc arena and keeps
  large allocations in the dedicated child. This can reduce page faults
  on subsequent jobs. It can also keep gigabytes resident between jobs.
  Use it only with known memory headroom. It requires glibc with the
  supported tunables and a dynamically linked glibc worker. It refuses to
  replace existing `GLIBC_TUNABLES`.
* `--low-memory` selects the fast prover's smaller codeword retention
  threshold. Use it for large batches when peak memory matters. It can
  cost extra computation. Small batches can take the same path either way.

## Pipe contract

Run `"$F" --prover fast --guest "$G" --worker-indexed 8` under a trusted local
supervisor. Use the [client's `prove` function](worker.py) or send the
following binary frames over stdin and stdout. Process one job and read
the complete response before writing the next. The worker opens no socket.

| Direction | Bytes in order |
| --- | --- |
| Request | One byte, 1 for SPHINCS or 2 for XMSS. A little-endian u16 count followed by that many raw records. |
| Success | Two little-endian u32 lengths for claims and proof, followed by canonical claims then proof. |
| Rejection with `--worker-indexed` | Zero u32, little-endian u32 body length, then a truncation byte and 1–16 pairs of little-endian u16 indices. |
| Rejection with the original `--worker` | Eight zero bytes. |

Both modes keep the same requests and successful replies. The indexed
body has 5–65 bytes. Each pair refers to zero-based input rows before
sorting. Equal indices mark an invalid signature. Unequal indices identify
the first occurrence and a later occurrence of the same key and message,
even when the signature changed. A row can have both issues. The worker
checks every row and reports in input order, signature first within a row.
The truncation byte is one if more than 16 issues occurred, zero otherwise.
Any issue rejects the entire job. The next complete request can proceed.

The Python CLI uses indexed mode. `prove` raises `RejectedBatch` with
`invalid`, `duplicates` and `truncated` fields for an indexed rejection,
or returns `None` on a legacy rejection. To exercise both formats, recovery,
unchanged proof bytes and a fatal short frame, supply at least five distinct
signed records from each scheme. The two intentional EOF errors go to stderr.

```bash
python3 "$B/fixture/check_worker.py" "$F" "$G" "$S" "$D/xmss.bin"
```

Invalid tags, counts outside 1–500 and incomplete frames terminate the
worker. EOF between frames shuts it down cleanly. An internal prover or
verifier failure can terminate the process. Discard any partial reply.
The stream is local process I/O. It is separate from the IC's Wire interface.

## Run a fixed-arrival pool

Build the fast worker above and generate the 500-row distinct
[corpora](../README.md#reproduce-from-the-repository-root) as
`$D/xmss.bin` and `$D/distinct`. Use a Linux host with glibc, cgroup v2,
a systemd user manager and Python 3.11+. Clear allocator overrides. Pin
one logical CPU per physical core. Adjust these masks to your topology.
Run the trials serially on an otherwise idle machine.

```bash
python3 -B -m unittest discover -s "$B/tuning"
for cores in 8 16 32; do
  for suite in xmss xmss-repeat; do
    taskset -c "0-$((cores-1))" bash "$B/tuning/pool-matrix.sh" \
      "$F" "$G" "$D/xmss.bin" "$D/$suite-$cores" "$suite"
  done
done
taskset -c 0-7 bash "$B/tuning/pool-matrix.sh" \
  "$F" "$G" "$D/distinct" "$D/sphincs-8" sphincs
python3 -B "$B/tuning/compare_pool.py" "$D"/{xmss,xmss-repeat}-{8,16,32} \
  "$D/sphincs-8" >"$D/pool.csv"
```

The [matrix](../tuning/pool-matrix.sh) rotates three policies. Each trial
starts a fresh fast pool inside a new 10 GiB memory cgroup, including the
driver. `default` uses normal glibc, `retain` selects `--retain-heap` in
each child and `compact` uses normal glibc with `--low-memory`. One process
owns each group of eight cores. Only the worker pool proves. The client
shares that CPU allocation.

The [driver](../tuning/pool.py) fixes every arrival before the first job.
After all guests are ready, it offers one job every `--period-ms` divided by
the process count. `--jobs` (1–128) scales by that count. A burst schedules
that many groups of 32, one group of 500 per process, then the same number
of small jobs. The next available worker receives the oldest queued job.
Each 32- or 100-row request selects one of three disjoint windows using
the job index modulo three. The 500-row requests use the full corpus.
Every request creates a fresh proof. No work is skipped when the pool falls
behind. Queuing and out-of-order buffering are bounded by the finite plan.

Queue time starts at the scheduled arrival and ends when the client thread
begins the request. Service includes local transport, all checks and the
first proof on each cold process. Hold time covers waiting for earlier
replies and consuming the complete input, claims and proof in an ordered
SHA-256 sink. The JSON includes every phase, counts at the end of the
arrival window and after drain, child CPU time and minor faults. The
[comparison](../tuning/compare_pool.py) rejects partial trials, mismatched
schedules, changed bytes and missing policies. It reports nearest-rank
percentiles and signatures per second over the longer of the offer window
and the time to last ordered delivery. Signing, networking and IC calls
are outside this experiment.

The driver samples summed child RSS about every 10 ms during work and
again 200 ms after drain. A sample can miss brief peaks and shared pages
can appear in more than one process. The kernel's cgroup peak includes
setup, the driver and other charged memory. At the end of that idle interval
the driver closes all worker pipes, waits for clean exits and records
remaining cgroup memory. This releases even retained heaps. The next trial
pays cold setup again.
