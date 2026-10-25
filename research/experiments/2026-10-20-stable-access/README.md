# Static stable access: ordinary screen

Base: `259047365d51268f2a37f70466d904b6f6638d48` (dense 4 KiB working set). Source: `994abbf57e4685dc39d6a50213532c8f72bdfa6e`, following implementation commit `da17894a` and concrete-Wasm trait-import fix.

The actual erased provider was `dyn Storage` in Store, TLS and collection helpers; Arena was already generic over Memory. `CurrentStorage` selects concrete `Arena<StableMemory>` for Wasm and `dyn Storage + lifetime` for native tools. All ownership hooks and read helpers preserve that type. The inherent Arena scoped read has a generic visitor; the native object-safe method delegates to it. TLS still holds its RefCell loan through the complete operation, and header generation, logical bounds, provider authority, frame finish/discard, epoch/quarantine and guard finalization are unchanged. No context epoch is used as an allocation pin. Ordinary module methods gain no Store argument.

Known prototype omission: RRts's optional Wasm stable-profile wrappers cannot be attached to the concrete provider. Move the observer below the canonical type only after measured ordinary benefit merits selection. No arbitrary Wasm backend plugin contract is preserved.

Pinned nightly-2026-10-15, checksum freshness and full locked offline metadata were used. Canonical builder: `rrts/tools/build.py --app fourcans --features ''`; target lease `/srv/shared/code/icrustmem/ver1/target`. First build failed with two concrete-only missing trait imports; its output/log is retained as `build`/`build.log`. Successful artifact `build-v2/reactor_cell.wasm` SHA256 `8a7b31783f0f4261a26e80692f81cc6a7a657ba867d227791d494f98311216cd`. Public Wire equals the selected reference.

Native qualification: 50 stable tests; final context run 8 includes an added genuinely non-static borrowed Memory test; 33 selected collection integration cases; 12 stable Store cases; nine common-carrier tests. All pass. Independent read-only source and IC reviews found no material safety or ownership findings. Wasm static dispatch still requires actual lifecycle tests before selection.

Small64 uses unchanged four-canister ordinary features[], 60 root + four child workflows, 1,980 steps, 600 endpoint messages, 1,200 wire items and 92 verified blocks. Candidate `small/small-audit.json` PASS preserves seven graph bytes, all exact work, source guards and complete trace rows.

| Complete replicated metric | Dense control | Static candidate |
|---|---:|---:|
| Instructions | 2,004,780,470 | 1,996,879,967 |
| Page access instructions | 462,880,000 | 469,280,000 |
| Rounds | 13 | 13 |
| Latency p50/p95/max | 2.4/6.6/6.6 s | 2.4/6.6/6.6 s |
| Heap/stable bytes after drain | 67,371,008/2,359,296 | 67,371,008/2,359,296 |

Net instructions fall 7,900,503 (0.394%). Non-page work falls 14,300,503 while page charges rise 6.4M. This is a modest complete-workload screen; Heavy16 supplies the selection result below.

The IC review cautions that ordinary call versus call_indirect opcode costs alone are small. The plausible extra benefit is optimizer visibility and scalar replacement; the result must be measured rather than projected from logical read counters.

## Heavy16 and selection

The same frozen ordinary artifact passes the complete matched workload and canonical audit: 18,000 root + 1,200 child workflows, 594,000 steps, 202,800 attempts, 180,000 endpoint messages, 360,000 wire items and 27,600 blocks; seven graph byte contracts and 1,024 sampled canonical block encodings match. All 47,279 raw rows and current/archive source/output hashes pass, with zero errors, traps, reoffers or rejections. The IC agent independently rehashed 596 archived/current source inputs, 18 outputs and 20 host inputs, then checked every page equation and function/complete total.

| Complete metric | Dense selected control | Static candidate |
|---|---:|---:|
| Replicated instructions | 653,114,199,925 | 645,918,032,397 |
| Page access instructions | 72,279,600,000 | 71,877,120,000 |
| Primary + tail rounds | 103 + 2 | 105 + 2 |
| Admission latency p50/p95/max | 43.8/55.2/58.2 s | 44.4/55.8/58.2 s |
| Receipt latency p50/p95/max | 45.0/56.4/58.8 s | 45.6/56.4/60.0 s |
| Physical calls | 3,218 | 3,169 |
| Heap bytes after drain | 269,484,032 | 269,484,032 |
| Stable bytes after drain | 295,043,072 | 293,011,456 |

Instructions improve by 7,196,167,528 (1.10182377%). Page fees fall 402,480,000 and the remainder falls 6,793,687,528. Retain this as an actual instruction win; it does not approach native RRT's 105,264,785,076 instructions / 49 complete rounds. Receipt latency excludes the IC ingress queue, as in the control.

Callback table indices are artifact-local. Control 879 corresponds to candidate 606 (Reactor turn and receive returns: 4,116 = 3,218 + 898 versus 4,062 = 3,169 + 893 executions). Control 895 corresponds to candidate 622 (timer executor returns: 381 versus 377). Compare roles rather than numeric table indices. The complete per-function rows remain in the raw audit and compact comparison.json.

Decision: **park static-only for this selection round**. The 1.10% instruction saving comes with 107 versus 105 complete rounds and worse admission latency. The broad signature update and optional Wasm profiling gap add completion cost. Parent explicitly instructed no production merge, no further build, and no lifecycle run for this unselected prototype. Same-artifact KEEP/trap lifecycle is therefore **unqualified, not failed**. No main source or documentation was changed by this lane; the source is retained on stable-round5/static-access.

Evidence is retained outside the sparse source checkout under rrt/tmp/stable-round5/static-access/: build-v2/manifest.json, immutable source archive and ordinary artifact; all native logs; small/ and heavy16/ guarded launch/process receipts, raw results, complete memory traces and audits; and comparison.json. The failed first build is preserved as build/ and build.log. The target lease was released before Heavy16; no further target use is planned.

A separate header/payload fusion experiment starts from dense 25904736, without this static alias, so its benefit is not conflated with this result. Repeated decoded Cell work and duplicate header/payload cache lookups remain possible CPU hotspots; no stale-generation or epoch-only shortcut was introduced here.
