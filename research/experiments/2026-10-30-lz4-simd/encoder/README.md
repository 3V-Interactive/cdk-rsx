# LZ4 encoder SIMD128 experiments

The hybrid candidate improves the matched packed Reactor microbenchmark and
awaits the parent lane's combined and Heavy16 gates. Both candidates preserve
standard LZ4 block bytes and pass actual-Wasm interoperability.

| Candidate | Source | Result |
| --- | --- | --- |
| [Vector-first](screen/README.md) | `972adb00`, benchmark union `dfd9718a` | Rejected: packed compression body instructions rise 4.790–5.738% |
| [Inline scalar prefix, then SIMD](hybrid/screen/README.md) | `de0a6840`, benchmark union `52301b18` | Packed compression body instructions fall 3.239–3.956%; long-repeat gain retained |

Each featureless screen passes 8,128 actual-Wasm cases and all 22 measured rows.
All 7,814 compressed blocks match baseline bytes exactly. Pages, output bytes
and final footprints match; hybrid random-input and decoder controls are exact.
The separate direct-helper probe and full application selection remain with the
parent lane. Native tests, compiled code shape, body counters and complete
validated calls have separate receipts in the linked reports.

[Research notes](research.txt) preserve the source reference, safety argument,
initial plan and native scope. Original source worktrees, rejected alternatives,
canonical artifacts and raw result archives remain intact. This lane holds no
Cargo lease and has shut down its private measurement servers.
