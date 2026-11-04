**Passed: two real canonical revision pipelines overlapped and published the correct same-interface V1/V2 artifacts.** No fixture, SDK or lockfile was edited. Both builders used the ordinary shared `ver1/target`, `.cargo-home`, pinned compiler and three-job limit. One outer `trial-fixes-build.lock` covered the **pair as one batch**; each pipeline was launched immediately as a separate OS process. The permanent builder's application gate serialized only its conflicting acquisition phase.

The unchanged [recursive-folders fixture](/srv/shared/code/icrustmem/ver1/tests/fixtures/recursive-folders/src/lib.rs) has identical Candid for both definitions while its implementation/memory revision changes. V1 used default features `[]`; V2 added only `--features revision-two`. Both canonical commands included `--offline --locked` and unique destination stems. execution.json records the exact argv, environment paths, process IDs, exit codes, source inventory and artifact comparisons; [run.py](run.py) is the batch driver.

| Result | V1 | V2 |
|---|---|---|
| Real builder exit | 0 | 0 |
| Library | `recursive_folders_canister` | Same library/shared Cargo path |
| Resolved features | `[]` | `["revision-two"]` |
| Prepared Wasm bytes | 989,981 | 1,302,934 |
| Wasm SHA256 | `12c21ad1d4d211b4716425d906478e5824cdcb0230154a94a61e5a1b8cd457bd` | `26db0a6d7579e6c2d80f90e687fd3cea898655cc46e339b4502a51a257c78030` |
| DID SHA256 | `3c11cf1537cf1871261396b6360621722d07b53071cbf35b3e0c85393b6977c0` | Identical DID |
| Matching serial artifacts | All six byte-identical | All six byte-identical |

The compared files were `.wasm`, `.did`, `.memory.json`, `.inspect.json`, `.toolchain.txt` and `.build.json`, against cleanup's [serial references](/srv/shared/code/icrustmem/research/experiments/2026-10-17-trial-fixes/cleanup/artifacts/standalone). The complete build receipt therefore also agrees on native/Wasm feature selection, raw Wasm hash, captured tool hash and canonical profile. Each concurrent and serial `SHA256SUMS` independently verifies its six files. Checksum manifest text uses the respective artifact stems; its bytes are not expected to match across different names.

The canonical processes' observed lifetimes overlapped by about **0.77 seconds**. Read-only `/proc` sampling also captured V2 waiting on the exact application gate while V1 held that same gate inode. This establishes internal concurrent pipeline execution and the intended physical-namespace exclusion, rather than sequentially invoking two commands under separate outer locks. qualification.json retains the selected owner/waiter observations; process-observations.json retains all samples. Sampling follows children from **all** parent threads. Snapshots are non-atomic observations, not a claim of continuous FD visibility.

These were cached builds; the approximately 1.31-second batch duration is operational timing, not a performance benchmark or fresh-compilation measurement. The original deterministic process tests remain the forced-interleaving and cancellation/orphan regressions. This run adds real canonical same-interface artifact/reference agreement with the actual toolchain and cache paths.

All **269** captured SDK/fixture/build-script source and lockfile inputs match before/after: before, after. The fourteen serial reference files also match before and after. No private staging directory remained. Both owned canonical processes were waited/reaped; no server was started. The common batch lock was released immediately after artifact/source validation, and the performance peer was notified to proceed.

The exact matching serial Wasm bytes already passed actual PocketIC 16 recursive installation, V1→V2 conversion/KEEP, same-version KEEP, alias preservation, stable-image checks, cycle rejection and ordinary operations in cleanup's [report](/srv/shared/code/icrustmem/research/experiments/2026-10-17-trial-fixes/cleanup/artifacts/standalone/report.json). qualification.json records that report's hash and checks its recorded V1/V2 Wasm/DID hashes and features against this pair. Per the requested scope, no second PocketIC run was needed for byte-identical modules. This does not attribute any new runtime/performance result to the concurrent build test.

One initial [attempt](attempt-1) was interrupted by this lane's observer: a transient `/proc/PID/fd` `PermissionError` propagated and its cleanup stopped the still-running V2 builder. V1 had already completed. The observer was corrected to tolerate process-observation races, the exact initial driver/logs/partial artifact set were preserved, and the full pair above was rerun successfully. Production builder/fixture/SDK inputs were unchanged between attempts. This was an instrumentation failure, not a build or revision-integrity defect.
