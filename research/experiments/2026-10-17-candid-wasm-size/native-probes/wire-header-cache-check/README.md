This standalone probe checks the observable decoder contract with and without the
wire-header cache. Run from the worktree root:

```sh
bash research/experiments/2026-10-17-candid-wasm-size/native-probes/wire-header-cache-check/run.sh
bash research/experiments/2026-10-17-candid-wasm-size/native-probes/wire-header-cache-check/registry-baseline/run.sh
```

Both scripts use the pinned compiler and cached dependencies. Set
`CANDID_CACHE_PROBE_TARGET` to an isolated Cargo target directory when another
measurement is using the workspace build target. The eleven tests pass against
both the experiment candidate and registry Candid 0.10.38. They check exact quota,
stricter header and type-table limits after population, changed or truncated value
bytes, independent argument cursors, recovery and consumption after errors,
dynamic expected-type environment isolation, and oversized-header fallback.

The cache retains only the most recent eligible, fully validated wire header and its
immutable type graph. Admission requires at most 4 KiB of wire header and 256
original table entries. These are admission limits, not new decoding limits and
not a claim that the retained heap occupies only 4 KiB. Schemas exceeding them
still use the ordinary decoder and leave the previous cached entry unchanged.
Alternating eligible wire schemas replace the one slot; repeated calls with the
same header can reuse it. Each decoder reads values from
its current input and charges the original header quota. A stricter configuration
takes the original parser path so its diagnosis and validation order are kept.

A fully validated header may be published before a later decoding-quota or value
failure. No value or subtype success is cached. All values, limits and quotas are
checked afresh, and IC traps roll back heap writes. Native failures can leave the
bounded valid-header entry available for a later call. Queries discard their heap
changes, so a query miss does not warm the next query unless an update or lifecycle
hook has already retained the corresponding header.

The initial combined-candidate receipts and both test logs are in `evidence/`.
The native attribution snapshot records an earlier isolated cache proof, including
its exact runtime/derive patches. For the 312-byte, 26-entry fixture header it
reduced constructor allocations from 331 to 3, and retained 13,326 requested heap
bytes after the first decoder was dropped. The second decode retained the same
amount; replacement with an empty header reduced it to 62 bytes. Host timing is
supporting attribution only; use the experiment's PocketIC reports for IC costs
and query qualification.
