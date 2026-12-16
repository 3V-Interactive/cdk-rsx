# Cost of two ways to write a pure Rechain reducer

The [Heavy16 ledger](../../../benches/rrt/canister/src/ledger/mod.rs)
already computes a small plan. A pure decision can copy its entire record
or take an immutable borrow and return only the changed fields. The
borrowed version saved 414,000 instructions across 27,600 dispatches, an
average of 15 per dispatch. That difference is small enough to treat the
cost as flat for this workload. Copying the whole record added 0.05260%.
These prototypes have since been replaced by the
[shared owner transition](bench-2026-12-16-owner-transition.md). The [verification
rehearsals](../../verification/experiments/2026-12-16-pure-reducers/README.md)
describe what each application still has to establish.

## Matched Heavy16 work

| Variant | Replicated instructions | Change | Cycles | Wasm bytes |
| --- | ---: | ---: | ---: | ---: |
| Original direct plan | 94,810,626,822 | baseline | 365,378,032,644 | 2,435,182 |
| Same ledger, initial SDK overlay | 94,810,626,822 | 0% | 365,378,032,644 | 2,435,156 |
| Full record, second snapshot | 94,886,193,222 | +0.07970% | 365,529,165,444 | 2,437,261 |
| Inlined, second snapshot | 94,877,140,422 | +0.07015% | 365,511,059,844 | 2,436,940 |
| Full record, retained read loan | 94,860,497,622 | +0.05260% | 365,477,774,244 | 2,436,678 |
| Borrowed record, compact plan | 94,810,212,822 | -0.00044% | 365,377,204,644 | 2,435,110 |

The historical full-record control
derives value traits, selects `Value` and returns the complete new record.
The guarded implementation prevents intervening writes through the same
Store binding. It releases the read loan before taking the write loan and
avoids the second snapshot. An unchanged field can still cost work to copy.
The historical compact-plan control
passes a reference to the private record and the action to an ordinary
function. The original `Commit` writes its result. This path relies on the
application to keep the owner and routing stable through admission.

Every measured variant completed 18,000 roots, 1,200 children and 594,000
steps in 48 simulated rounds at 600 ms. Each processed 202,800 attempts,
180,000 endpoint messages, 27,600 dispatches, 360,000 Wire items and 2,418
physical calls. No ingress rejections, reoffered frames or traps occurred.
The audits checked 1,024 canonical blocks and 44,216 trace entries per run.
All 25,041 replicated executions together incurred 47,787,360,000 page
instructions, included above. There were 317,201 accessed and 280,141 dirty
64 KiB heap regions. The 19,175 queries cost 8,908,251,746 instructions.
The fleet ended with 481 MiB of Wasm memory and no stable memory in use.

Workflow admission to completion p50, p95 and maximum were 4.8, 11.4 and
18.6 seconds. Root receipt to completion was 4.8, 12 and 19.2 seconds.
These are simulated PocketIC times. Concurrent host jobs make wall-clock
speed unsuitable for comparison. No mainnet throughput claim follows.

## One sparse change

A separate local payroll prototype used Nyxus, a two-key transfer and a
counter. In two fresh sessions each, 18 updates yielded six accepted
transfers, ten refusals and two expected traps. Three timer and callback
executions bring the replicated count to 21. Queries, pages and installed
outcomes matched. The first adapter added 8,958 instructions to the original
pair helper. With inlining it added 978. Keeping the loan reduced the original
15,385,636 to 15,376,280, a saving of 9,356 or 0.06081%. The successful
transfers each saved 1,222 to 1,306 instructions. Two same-account refusals
each cost ten more. All four variants incurred 13,040,000 page instructions,
36,001,762 instructions across 105 queries and 481 Wasm pages.

The sparse test has no latency measurement. It does not predict the cost
of a deep tree, large keys, Hylix or other application layouts. Repeat
measurements for each hot operation with the actual retained population.

## Source and reproduction

Both controls are retired. Retrieve their original patches from the unified
repository and use the benchmark recipe at the measured revision.

```sh
git show c7f0a77d6aad710cf67ca87c64c4dd316c727c6b:benches/rrt/controls/rechain-pure.patch > "$scratch/full-record.patch"
git show 5dcd64e5790be4dd83a6a69f8c2756fbd04f3f48:benches/rrt/controls/rechain-pure-plan.patch > "$scratch/compact-plan.patch"
```

Run the [Heavy16 workload](../../../benches/rrt/README.md)
with the pinned compiler, one private target per worker and the same
PocketIC 16.1.0 server, SHA-256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
Use a separate fresh build and result for each variant. Keep the public Wire
interface identical and run the complete independent audit and five lifecycle
checks. For these runs the server simulated sixteen same-subnet canisters,
30 arrival rounds at 1,000 roots/s, 1,024-item batches limited to 1.9 MB,
500 million instructions per turn, 4,096 concurrency and 40 callback permits.

The base is unified commit `5737dc437704ceff3cdbe000ccec9ba37979b0ee`,
SDK tree `e1ea02a47b4c940e7dd885d3b4bfaa5d64743d2a`.
The experimental variants overlaid the Rechain reducer files on that
revision. The integrated version is
`c7f0a77d6aad710cf67ca87c64c4dd316c727c6b`, SDK tree
`e7f2d5ff84e526159fc5df27ca2721a58bf82164`.
A fresh build of the guarded control on the integrated revision reproduced
the measured raw and prepared Wasm, Wire and retained memory descriptors
byte for byte at the same build location. The payroll control rebuilt with
the integrated reducer files also reproduced the measured image and
instruction totals. The two control patches have SHA-256
`ac45f6e66be92cb38bf1607b1b2503fbf757e50979d3363c4c154ea3435607e8`
and `1963efa71bfea1bce2241b18c221d8a06b658e65ea5c08b172233c50f3f25965`,
respectively.

Each SDK digest hashes lines of lowercase file SHA-256, two spaces, the
relative `cdk-rsx/…` path and a newline, in path order, for all SDK inputs
in the canonical build record. Source closure hashes use the original
absolute locations. The two builds of the unmodified ledger demonstrate
why locations matter. Rebuilding the original sources under the location
of the SDK-only control gave the same 2,435,156-byte Wasm as that control.
The 26-byte difference between locations cannot be attributed to the API.

## Recorded build identities

| Build | SDK files | SDK SHA-256 | Original source closure SHA-256 | Wasm SHA-256 |
| --- | ---: | --- | --- | --- |
| Original | 1779 | `1a172a65c643472593a326b872b666464bbcdd1f7462d0cb38bf7bb2125a9ea6` | `f7dac776dc7db032cf41ad82b38cf6e110324bebf192c6ac752f12c1a3f1ef58` | `9c241563381a5290b371f063b4bcd19f8f83f8d4b1e945dd7e70dd088b31eb1c` |
| Original, second location | 1779 | `1a172a65c643472593a326b872b666464bbcdd1f7462d0cb38bf7bb2125a9ea6` | `654a0ca627fe6c82b5a62c883a19ae6f585ce3b8b94383c0f0c5b991a9f97919` | `5b0d5800b438fb05ec281986424c94c1d7a02ac3c30551d6d6b2a3ac2b68cdad` |
| Existing ledger, initial overlay | 1780 | `6ff0a4fd367cef3d5b46e971988ffb3dfe1e7e870739f58599737a6e0bcbc00a` | `d39ffc453a4974d060921ade5eeda6f474768c8d62f305b42f53a444a99754eb` | `5b0d5800b438fb05ec281986424c94c1d7a02ac3c30551d6d6b2a3ac2b68cdad` |
| Full record, second snapshot | 1780 | `6ff0a4fd367cef3d5b46e971988ffb3dfe1e7e870739f58599737a6e0bcbc00a` | `e88dde3ca61ec4a7b61103ccc0b8ea883a4c205e20a3d7ff05b6518f1e1f609c` | `96319ed2aa551d1ef70d991caec781535b010cccf8cefeba5b57b531942414ac` |
| Inlined, second snapshot | 1780 | `4d907d80ec0fd6d05cda8177cb4be015de309ebedb16aa1dc8d1e0c8e17ee611` | `0af04731b898e41f08d3f13e448a0a70fca15cc77ab1d43905a69151d7ea4f04` | `6cd1fb23386019bd4efc558a5645acc42b1e9fb0975ee5874edafa5639575bfb` |
| Full record, read loan | 1780 | `461b3190bdb91e263a1099ec21b9309381f402d8fbec76199b1ad35a15b80e6b` | `8e29940001152796a9fd2ad544bbdb2919ff0a9aa0b2c2ec130fa168be30e588` | `ec22ecb2b413a1339cd023f36804e252bc3c9ccbd99163785f524d7dcde52383` |
| Full record, integrated rebuild | 1781 | `f10fde8ded5d9022b03356bcf0127378f9951f558c601eeb0d223276e2277c71` | `b058f998c6fef624e1033ae51b69beeb72d983bbdbf425de44991941bf2a6d4c` | `ec22ecb2b413a1339cd023f36804e252bc3c9ccbd99163785f524d7dcde52383` |
| Compact plan | 1781 | `f10fde8ded5d9022b03356bcf0127378f9951f558c601eeb0d223276e2277c71` | `51eb822e58f306fe7ca82fb76582f015b9d567aa40eb7e714b28f01be929eac8` | `bc143cb3b5352951f5fca2d4f8894c7502d1a9728f8a0468af363271ba3e5f45` |
| Payroll, pair helper | 1779 | `1a172a65c643472593a326b872b666464bbcdd1f7462d0cb38bf7bb2125a9ea6` | `9dcb8c6a0981950e0328fe063690f4fe6106478c2c9daa45230a628b439c4d4c` | `354d175e3c4fa596821dfdaa9e635c64e9eadb519700ee6871dc4bdebe2be707` |
| Payroll, read loan | 1780 | `461b3190bdb91e263a1099ec21b9309381f402d8fbec76199b1ad35a15b80e6b` | `19626a08afb10c376af51e7f0bdd102844227fb1216447265e3c46054b2e7b01` | `757b3495b1ee512debc88e3bda1ea22ced6708fd01566c02f3e09fc68043ab09` |
| Payroll, integrated reducer files | 1780 | `1c410b7bd70aad827ba93678388cf939ea4ffbb266116feb2e07de4ae0811cc9` | `d4facbbe0fec052199e7e4812cef58bb74eb097a5a37acd112d4077225f20a06` | `757b3495b1ee512debc88e3bda1ea22ced6708fd01566c02f3e09fc68043ab09` |
