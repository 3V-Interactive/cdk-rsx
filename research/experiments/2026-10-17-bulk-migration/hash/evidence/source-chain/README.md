# Physically reproducible source chain

Start from `1eadee26811bbee62521ae24abee52154adda695`. These literal
`git format-patch` files preserve each SDK experiment and its tests; no failed
implementation survives in the selected SDK.

| Patch | Commit | Purpose/status |
| --- | --- | --- |
| `01-sdk.patch` | `c622e979703e886e613779eb9ef45bbf12258e72` | Initial grouped implementation and tests; IC performance rejected |
| `02-nested-test.patch` | `4ff5e98` | Nested constructed child/alias regression |
| `03-bench-separate.patch` | `c9e0488` | Canonical API inventory/cases only; keep separate from SDK gates |
| `04-narrow-rejected.patch` | `3788e22` | Changed-group publication and small fallback; general public path rejected |
| `05-inline-policy.patch` | `d135ec590a630aec6f7a86c964b7cf88fa0b3284` | Inline point-order policy; residual Set/external regressions rejected |
| `06-lib-test-helper.patch` | `08a80f4` | Fix removed internal cursor helper calls in library tests |
| `07-private-only.patch` | `0a702c82528271f94a37b33d529ee835f4c9560e` | All public batches sequential; private grouping rejected by later-op gate |
| `08-ordinary-target-1c4f90a.patch` | `1c4f90aae6c602d7cf6060ce4b9767a3b799ab2b` | Selected ordinary destination allocation order and located source reads |

Apply 01, 02, 04, 05, 06, 07 and 08 in order for the selected SDK. Patch 03
can be applied separately; it changes no SDK bytes. Omitting it changes the Git
commit lineage but not the runtime inventory. `final-attribution.json` records
all patch SHA256 values and `freeze-1c4f90a.json` records the selected runtime
inventory. `full-private/interruption.json` explains the deliberately partial
rejected 0a gate; both its complete pairs and unpaired raw rows are retained.
