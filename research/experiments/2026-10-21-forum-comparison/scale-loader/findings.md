# Small ordered seed-loader probe

The ordered seed queue passes on all four frozen Small applications. Every one of the 19 request payloads and intermediate Stats responses matches sequential population. Final population checks match, with zero business conflicts and identical complete guest instruction/page vectors for all 152 physical seed executions across the eight cases. Raw trace hashes, installed module hashes, counts and availability checks pass.

| Arm | Sequential ms | Queued ms | Descriptive reduction |
| --- | ---: | ---: | ---: |
| heap | 541.7 | 480.8 | 11.2% |
| stable | 940.4 | 894.4 | 4.9% |
| rsx | 522.3 | 443.7 | 15.0% |
| motoko | 857.9 | 792.8 | 7.6% |

This is one Small pair per arm on a shared host, with sequential first. It does not establish a full-scale speedup. Keep the qualified sequential loader and current results. The prototype is only an optional starting point for future iteration.

The pinned client submits, ticks and reads ingress status for every normal update. The prototype submits distinct ordinary 500-row-or-smaller calls, using public setTime to give each one a distinct delivery timestamp, then awaits the last and reads completed predecessors without extra ticks. Each seed phase drains before the next begins. Ticks drop from 19 to 5, but client POST operations grow from 57 to 62, with five additional getTime reads. Small wall savings are therefore modest.

Do not queue same-time dependent seed calls: current local IC source sorts by delivery timestamp, and equal timestamps do not guarantee FIFO. Public createDeferredActor exists, but its completion closures always tick; the prototype uses the existing typed client methods through the pinned, TypeScript-private PocketIc.client property. There is no new HTTP client, server API, actor endpoint, batch size or instruction limit. Clock advancement is appropriate only for these pure apps with no clock-dependent business behavior or timers.

The first attempt failed on the pinned client optional raw_caller encoding. The final attempt uses the same omitted-caller default as awaitCall. Both evidence sets remain preserved. All work used one separately owned server/instance; it is stopped. No root-owned instance was accessed, and no frozen runner/helper/app was edited.

The [compact proof](findings.json) preserves exact result, source and eight trace-receipt hashes. Full results, probe source and raw traces remain in the ignored playground; their original paths in the JSON are provenance. This retained note does not adopt the loader or claim a Large-scale gain.
