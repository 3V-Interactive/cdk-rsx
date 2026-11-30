# Fixed build roots and exact cross-root KEEP

The Round 3 snapshot at unified repository commit
`4c57b5943ff45130649d3e46429c7601939cbaa8` (SDK tree
`087b314d4f2d7a8b0a4a1b9f403a340497304803`) supplied both the
standalone Quickstart and the canonical builder. The installed checks used
PocketIC SHA-256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
[Round 3 control](../build-roots.md)

## Use the same real roots in release builds

Build with a fixed real checkout, toolchain, Cargo home and target directory
inside the release worker or container. Use one owner per target/cache and a
fresh artifact directory. The builder resolves paths before passing them to
Rust, so symlinks that point to a different checkout or cache still change the
compiler inputs. Compare the effective `compiler/wasm64-unknown-unknown`
policy in the installed release's receipts with the candidate at release
preflight. A matching policy still requires the applicable installed upgrade
test. [Building and remappings](../../../../../docs/building.md)

The fixed-root rerun used A's real roots from Round 3 and a fresh output under
`tmp/round3-handling/compat`. The full source inventory, all emitted policy
records and prepared Wasm SHA-256 matched the frozen A artifact. The existing
Quickstart runner admitted each direction between the original A and its
rebuild. Each direction started from 33 scores, checked them after KEEP and
verified fresh writes.

## Quarantine the exact cross-root pair

`qualify-compat.py plan` and `verify --plan` verified the original A and B
receipts and proposed one alias for `compiler/wasm64-unknown-unknown` in
context `eec7f6c13110cf7fe5abf2083a192bbd57629565135a50726db04e9dfd9b935b`.
The alias maps B's raw compiler identity to A's identity. A fresh build at
B's original roots used the exact plan aliases through
`--compatibility-candidate`. The coordinator's candidate check verified
the original proposed context and raw identities, effective A identities,
and the exact source closure plus the single staged alias file.
[Qualification guide](../../../../../docs/compatibility.md#compare-test-approve)

| Artifact | Prepared wasm64 SHA-256 | Effective compiler identity |
| --- | --- | --- |
| Round 3 A and fixed-root rebuild | `af2065c1b56d6f4891c806638abe474011f0eee6aff8db1eb91df6485c373458` | `d827bf95d24c8828ecf4020b2ff1ac5c9a4f5f0ed5ba71c3ca6cf5c45b87e3ec` |
| Round 3 raw B | `bc3adc8ad16d26c7428eddd26d0e6e93f8479ea27df1d7ace229823fe6c8141c` | `9336508a6dc1c5822497b28fe4359ceb0b3d602c4013d0dc03aca3ce7ee143c7` |
| Quarantined B | `6a7e7b5c50f98958144584c25f7f6dfe708f54241d4c43e420c979ba167385da` | `d827bf95d24c8828ecf4020b2ff1ac5c9a4f5f0ed5ba71c3ca6cf5c45b87e3ec` |

Installed A and quarantined B admitted KEEP in both directions and preserved
all 33 scores and write access. The raw B control still rejected in both
directions and preserved the original module hash, scores and write access.
The maintained Quickstart runner uses one populated canister per direction.
A private adaptation also installed A, upgraded the same canister to
quarantined B and wrote new scores. After KEEP back to A, it verified B's
new scores, removed one and wrote another. Each transition asserted the
installed module hash. The native reopen and service-rebind test passed with
`cargo test --lib`. An initial unfiltered native run also surfaced a
documentation example that still imports the original `quickstart_canister`
crate name in the renamed standalone copy.
[Quickstart runner](../../../../../tests/pocketic/packaged-quickstart.mjs)

The exact Quickstart case uses the quarantine build and focused native and
installed checks. The full coordinator requires distinct layout, meaning and
late-restoration trap controls and an installed forward/write/reverse
sequence. The maintained full gate targets the mixed-engine composition
fixture.

## Full qualification gate on the composition fixture

A separate private copy of the same SDK and the maintained composition fixture
used two different real Cargo homes and targets. Both raw builds used the
same standalone app package, lockfile and source. Their plan contained one
compiler alias from raw
`e38e58f79d80c625635f7ce5dfba22f1220a37e4a6f34e2a3dcbea823aab1a26`
to effective
`4b4b216f52ff5eeb32f0daf06628bddf890287b3dd159ae21efa49801dcf82bc`
in context
`4d8d2fb7ccb2fb60caf9b32d19b956efbede059d1dc7950b30bf76cba9841b13`.
Three private copies of the app supplied the control images. One added a
retained field, one changed an explicit interpretation dependency, and one
trapped after writing during restore. The coordinator checked the controls'
matching package configuration and quarantined policy inventories.
[Composition fixture](../../../../../tests/canisters/engine-composition-probe/README.md)

The actual `qualify-compat.py run` and `verify --qualification` passed both
gates. The pair gate verified both frozen receipts and the pinned compiler,
then ran the same-source compatibility, memory ABI and Store tests. It reported
96 Rust tests and doctests passed with one ignored, and 16 Python
qualification-tool tests passed. The maintained PocketIC lifecycle runner
passed all eight checks. It populated 256 Minima and 256 Hylix entries,
verified values and all 458,752 stable bytes, upgraded forward, wrote and
upgraded back, wrote again, then upgraded forward once more. The raw B,
layout and meaning controls rejected. Both the trapped update and the trapped
restoration rolled back all observed values and exact stable bytes.
[Full lifecycle gate](../../../../../tests/pocketic/compatibility-lifecycle.mjs)

| Composition artifact | Prepared wasm64 SHA-256 |
| --- | --- |
| Baseline A | `f041b7e0b5418126c2d80f61f6628f43285f167ac18bca3cc46a34afe7f57e7f` |
| Raw B | `aefa6b0935ad7e63d4ae5e3f998e34b932605a5e1865797900086cfe9b5ca0e9` |
| Quarantined B | `85d8cc4c613c6323aea59a0bf1d50d2497fae58f95f190c1d0975c42bb38d31f` |
| Layout control | `2a377f973a69f0342c072d4ead75452842aeda7dae91804bc82e6f8496b482b2` |
| Meaning control | `048972ab0aee59696b1e849446f62829859ee3f556b81288aa75115cc91c7fe9` |
| Late-trap control | `be682ea2abc32e7e6be31162b79231b8d7fb9782185bd3d9b90a535180d7b67d` |

The local qualification record SHA-256 was
`da37db884bf4750e6d18ea6aa41eff30e5822470616f768e78b6143469f65bef`.
The exact tested pairs are quarantined evidence. Registry approval remains
a separate maintainer step, and both approved indexes have the original
empty-index SHA-256
`5c791ab2540290622789915aab0c9f597213e0a6f308e92343951852b7ac4c37`.
