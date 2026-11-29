# Generated Takt workflows through pending-work KEEP

The pending-work fixture now uses the same scoped `generated::Workflow<Ops>`
as an app. The operations binding supplies `LOCAL_UPGRADE_SOURCE`, and the
root pins that same source contract. All 17 existing generator cases retained
their graph signatures and source maps. Their generated definitions forward
the new opt-in constant, whose default keeps the full-drain policy.
[Takt evolution guide](../../../../cdk-rsx/crates/cdk-rsx-takt/docs/evolution.md)

Both pending-work fixtures now run their complete Takt scan inside the checked
suspend in the installed image. They keep the separate SDK and Reactor drain
checks and validate the new bindings before arming Reactor. A local rehearsal
started from the updated prototype fixture as its simulated production V1.

The frozen verification source was `6eba2e7961504d57ed7796cd7815be01f9abbb7f`
with the generator, fixture and authoring-freshness changes. Its tracked diff
SHA-256 was `3a4876f12101e003473d7afc4585a8996ad87510a0703d5322bd71367b3958e9`.
Both dispatch artifacts recorded the same complete source-archive SHA-256
`4c428d1990f912bd1494c742ff623435efbb89ca0ac826e59fde4b7d2d4a789a`.
Their installed wasm64 replay used the pinned 2026-10-15 toolchain and
PocketIC executable SHA-256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.

| Role | Prepared Wasm SHA-256 |
| --- | --- |
| Dispatch V1 | `818243340b532d87ea1ef07b72b4ea8008b996129569007a239b4f7a1312ffa7` |
| Dispatch V2 | `acd2e6cf8a7d8758a5f97e688c0bee4c309e0029fcb27928f5354caa725b32f4` |
| Side-by-side V1 | `6d0c96d5a6dd77ba2c297f0df326f5824460c0bbe592f82d76ef0a63a751c6f4` |
| Side-by-side successor | `1190f9b4e2ce16a43ece9124fedc6be8223bcb8b4641277327cd237b0bb6a955` |

The dispatch test passed all five groups through the original generated V1
client. A live callback refused KEEP, failed restore preserved the queued
intent and known reply, and successful Running KEEP sent the intent once and
consumed the known reply without resending. The four side-by-side groups
preserved both workflow deadlines and namespaces and rejected an undeclared
downgrade. All seven pending-work native tests passed.
[Dispatch runner](../../../../tests/pocketic/dispatch/pause-lifecycle.mjs) ·
[Side-by-side runner](../../../../tests/pocketic/takt-side-by-side-lifecycle.mjs)

The native generator suite passed, and the build-freshness fixture passed eight
same-size JSON changes over older mtimes. The freshness fixture now selects
the namespaced optimized BLAKE3 package used by the real workflow build scripts.

The four-image pending-work runner then passed all ten groups from clean
`a8292326f0d8fd112b88ff8e368c2a4bad448ca8` on the same pinned PocketIC binary.
It used the V1 artifact's generated Wire runtime and verified 1,911 file
hashes per prepared image. It refused a changed source at catalog admission,
refused a changed namespace during rebinding, and preserved the original
operation through explicit reconciliation without reissuing the call.
[Four-image runner](../../../../tests/pocketic/pending-local-lifecycle.mjs)

| Role | Prepared Wasm SHA-256 |
| --- | --- |
| V1 | `8c82399901cc144b76c843e08f6ae93397cce81cf5299272780ff093b971f2fa` |
| V2 | `b3ffa54efa8e5235fdb9c7c63b430839514bd609f86cbcc8acee2b203b5b01f7` |
| Changed definition | `34a95751a3f329a4c4f4ce9adc79161b8e8fcd364eea683bcdf299c6636af025` |
| Changed namespace | `e4e0f2426fda24bdfe4cad6106df6f482f4cdf3380ae3f434a5270cb12828f61` |
