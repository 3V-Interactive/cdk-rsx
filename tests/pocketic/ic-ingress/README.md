# Inspection, peer calls and publication

Run the [ingress desk](../../../verification/targets/ic/examples/IngressDesk.tla)
comparison with the [local PocketIC tools](../README.md), `wat2wasm`
and the [pinned TLC JAR](../../../verification/docs/workstreams/async-delivery.md#run-the-checks).

```sh
python3 -B tools/test.py run --task downstream:ic-services --output tmp/ingress-check
```

The [runner](run.mjs) installs a fresh [desk](desk.wat) for each schedule.
Its inspection hook writes a marker which must disappear before the update.
The runner reads the update count, publication flag and marker after each
attempt. The [comparison](../../../verification/tools/ic_services.py)
matches entry and publication against the seven TLC projections.

| Input | Expected behavior |
| --- | --- |
| Hook returns without accepting, accepts twice or traps after accepting | Each submission fails before the update. |
| A second canister forwards the byte the hook refused | The update runs. Its caller check denies publication. |
| Controller calls the update and the review callback replies | Both entry and publication persist. |
| The callback publishes and returns a reject | Publication persists. |
| The callback publishes and traps | The entry count persists. Publication rolls back. |

Review suspends for a self-call. The update and callback also check that
`ic0.msg_deadline()` returns zero. In this probe the controller set stays
fixed. Revocation, expiry, stale inspection snapshots, certified polling
and pruning are explored separately in the model. The probe checks the
client's error classification without verifying the certificate itself.
