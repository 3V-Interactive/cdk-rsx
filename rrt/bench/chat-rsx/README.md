# Chat workload harness

This preserves the fkinchat workload, ingress feeder, population and acceptance
checks. The copied baseline is under `../motoko-controls/fkinchat`; historical
source pins and adaptations identify the original comparison. Shared session and artifact helpers come from the factory
[PocketIC package](../../../tests/pocketic/); the workload
and its pinned client remain here.

The application source is ported to the selected native runtime at
[`rrt/examples/chat`](../../examples/chat). Its native tests cover
business behavior and rooted composition; fresh actual-canister business and
drained KEEP smokes also pass. Historical high-load Chat measurements
used earlier frozen implementations; they are not measurements of this port.
Current runtime performance selection uses [Heavy16](../fourcans-rsx/README.md).

The obsolete nine-output/old-receipt artifact packager has been removed. The
full Chat benchmark's artifact hookup and fresh population/performance campaign
still need adaptation to the canonical typed-root build receipts; do not use the
old packaging command or interpret archived results as current qualification.
The original workload remains available for that next campaign.

From this directory, `npm ci --ignore-scripts` and `npm test` exercise the host
helpers. The real public interfaces use generated bounded Wire metadata;
Candid remains only for required fixed management protocols. Normal application
builds use [the SDK builder](https://github.com/Neutrinomic/cdk-rsx/blob/d1db2f1b2e2e3a6d98bb0f248a5022d1e1c62567/docs/building.md).
