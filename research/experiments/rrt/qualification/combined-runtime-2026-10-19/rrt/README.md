# RRT Candid, Wire and admission qualification

These committed data exports preserve the four matched actual 16-canister heavy cells. The selected optimized Candid control is reused unchanged. No binaries or source archives are duplicated here.

| RRT cell | Source | Complete instructions (B) | Change | Ordinary rounds (primary + tail) | p50 / p95 / max (s) |
| --- | --- | ---: | ---: | ---: | ---: |
| candid-control | `553d134d` | 531.854009 | +0.000% | 86 + 2 = 88 | 32.4 / 45 / 48 |
| combined | `5c5ca0b7` | 523.687753 | -1.535% | 90 + 2 = 92 | 34.2 / 46.2 / 51.6 |
| direct-wire-only | `91db2333` | 528.372161 | -0.655% | 84 + 2 = 86 | 31.8 / 43.8 / 47.4 |
| admission-only | `14ac8f9c` | 525.688626 | -1.159% | 85 + 2 = 87 | 33 / 45 / 48 |

The combined candidate is not a throughput win: it completes in 92 rounds versus the control's 88. Independent reviews establish source identity, complete work, callback accounting and final certificate closure; performance selection remains separate. The two ablations isolate shared direct Wire decoding and immediate eligible coordinated admission on the same optimized Candid implementation. HRRT-only borrowed receive remains outside the RRT binary.

[qualification.json](qualification.json) indexes exact artifact hashes, all compressed assets, source commits, whole-entry totals and ordinary/observer placement differences. Each raw gzip is the original JSON byte stream and retains its manifest/configuration, round series, final per-canister state, complete entry counter before/after rows, primary certificate prefixes and measured publication tail. Each source-manifest gzip contains the original canonical input hashes; source bodies remain in Git. Original independent reviews and build/run guard receipts are included. Every asset records both compressed and uncompressed SHA-256 hashes.

Every cell completes 19,200 workflows, 594,000 steps, 202,800 attempts, 180,000 endpoint messages, 27,600 blocks and 360,000 Wire frames; all 1,024 canonical samples pass. The normal tail finishes all 16 certified prefixes at index 1724 with no application, transport or scheduler work left. Memory figures are later administrative logical Wasm samples, including reservation, not live payload or RSS. The direct-only setup preflight receipts are included. Native test-failure evidence belongs to the enclosing qualification packet and is not duplicated here. No runtime fix or discarded workload run belongs to these measurements.
