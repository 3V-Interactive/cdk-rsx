# One optimized start capture

One bounded capture completed successfully. The owned diagnostic server was shut down. No Cargo build, extra capture, viewer or origin-map retry was performed.

The installed optimized artifact is SHA-256 `6807abf0d6ba2693eee07513e985e86b1c3927e66dbb39bc0346f21ab06d4f83`, RRT commit `51d416d7f708d9ca1c04369263519795458b2998`, SDK commit `58fe22f45e3189ea374ddfc012c5b5a9fd701965`. `verifyBuild` checked all 1,002 current canonical manifest input/output hashes before installation; the preserved old-guest proof was not used. The binary is the original frozen PocketIC SHA-256 `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.

The runner adapts `../capture-small.mjs` without changing it. It creates four fresh canisters in an owned server beneath `/dev/shm/twhoptstart`, uses the same 16 Fanout arrivals and prior round-one settings, arms only cell 0 with `max_executions=1`, disables both byte masks, advances time by 600 ms and ticks exactly once. It then stops tracing, exports the raw trace and shuts down. The origin capacity is 1,048,576 ranges and the retained trace limit is 512 MiB. The runner's own path/hash, original helper hash, artifact manifest hash and exact settings are retained in `receipt.json`.

The raw trace contains four `start` attempts for the selected canister; exactly the first has an instruction profile. It has no dropped execution and `trace.truncated=false`. First-attempt accounting compared with the old e5 capture's first start is:

| Component | Old e5 start | Optimized start | Difference |
| --- | ---: | ---: | ---: |
| Complete instructions | 985,252 | 905,280 | -79,972 |
| Heap page instructions | 960,000 | 880,000 | -80,000 |
| Static instructions | 15,278 | 15,306 | +28 |
| Dynamic instructions | 1,070 | 1,070 | 0 |
| API instructions | 8,904 | 8,904 | 0 |
| Argument-copy calls / requested bytes | 6 / 152 | 6 / 152 | unchanged |

Every optimized static, dynamic, API and heap-page detail sum equals its ledger component. The ledger reconciles with zero adjustment and zero unexplained instructions. Profile, stack-detail and page-detail truncation flags are false. The module dictionary is available, but its origin map remains truncated; missing mappings are not inferred.

The old start accessed regions `{16,17,26,27,33,34,256}` and dirtied `{16,27,33,34,256}`. The optimized start accesses `{16,26,27,33,34,256}` and dirties the identical set `{16,27,33,34,256}`. Thus the access-only region 17 is absent, removing exactly one 80,000-instruction fee. The old first-fault proof in `../start-selected-wasm-sites.json` identifies that region's opener as the AdmissionPacket 16-byte schema constant loaded by `ingress::response`. This matched start observation is consistent with removing that schema load; it does not establish every later method's page footprint or the complete Heavy16 saving.

The raw export is `round1-xp3jw-ot777-77777-aaaaa-cai.json.gz`: gzip SHA-256 `a51000684f2a3e97a4177f1d491758ebfc3a172a8d9ab4c75713ed93fab3903d`, decompressed raw SHA-256 `65db3c4a22dc09238e4f485880ee58f6ab9d2d1e968c2667fdfd6ed835523a54`. Both match the receipt. The old comparison is the first execution of `../candidate-small-03/round1-xp3jw-ot777-77777-aaaaa-cai.json.gz`, independently reduced in `../candidate-small-03-start-review.json`.

This was a requested diagnostic concurrent with the root's separate full benchmark. No diagnostic host-wall performance claim is made. Complete Heavy16 instructions, latency, work, ownership/recovery and memory qualification remain the responsibility of that full run.
