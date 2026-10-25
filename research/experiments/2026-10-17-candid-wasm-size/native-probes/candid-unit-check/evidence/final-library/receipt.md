# Active vendored Candid library qualification

The frozen active runtime and derive passed both native library unit-test runs:

| Features | Passed | Failed | Ignored |
| --- | ---: | ---: | ---: |
| Default | 16 | 0 | 1 |
| Default plus `value` | 16 | 0 | 1 |

The ignored test is the upstream `test_serde_with_bincode`, whose source already
marks bincode's unsupported `deserialize_any` behavior. No tests were changed,
removed or newly ignored. The source hashes still matched the active vendor
when the receipt was finalized.

The experiment's main workspace cannot run this dependency's library tests
directly because Candid is excluded from its workspace membership. This probe
copied the runtime and derive, retained their package manifests and source, and
provided a separate enclosing workspace, development profile and lockfile.
Six missing development-dependency archives were fetched into the repo-owned
tool cache; the actual tests then ran offline and locked. `dependency-setup.log`
records that setup. The shared native target and endpoint fixture were untouched.

Both tests passed before the initial receipt step encountered an unrelated
offline metadata lookup for a dependency behind `cfg(any())`. Restricting Cargo
metadata to the tested native platform resolved that lookup. No runtime source
changed and no tests needed repeating. The receipt preserves both the original
executed runner hashes and the corrected reproducible runner hashes.

`receipt.json` records the compiler, feature selections, test commands, package
versions, upstream VCS information, complete runtime/derive source hashes and
the metadata correction. `default.log` and `default-value.log` contain the test
results. The private build target was removed; frozen sources and logs remain in
the ignored artifact directory named by the receipt.

This qualifies the existing native library unit tests. It does not execute
doctests, a full protocol suite, Wasm or IC operations; those are separate checks.
