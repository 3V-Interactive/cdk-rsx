# Observe `install_code` on a populated canister

From this repository, use the [PocketIC prerequisites](../README.md),
`wat2wasm` with annotations and the [pinned TLC JAR](../../../verification/docs/workstreams/async-delivery.md#run-the-checks).

```sh
python3 -B tools/test.py run --task downstream:ic-services --output tmp/upgrade-service-check
```

[The probe](run.mjs) installs a fresh [V1](desk.wat) for every schedule.
V1 initializes a Wasm byte, a stable byte, a certified byte and a timer.
Its pre-upgrade hook writes new values and saves the observed version.
Each candidate has a different initial global. A successful post-upgrade
hook checks that the timer was deactivated and saves its own version.
The host checks the installed module hash, verifies the certified byte
with the local subnet key and samples memory, globals, version and timer
in one final update. Reading the previous timer also deactivates it.

[The runner](../../../verification/tools/ic_services.py) compares 15
observations to [UpgradeDesk](../../../verification/targets/ic/examples/UpgradeDesk.tla).
Twelve schedules cover KEEP, replace, skipped pre-upgrade, post-upgrade
publication, reinstall, a public marker, three trapping stages, a missing
option, a missing marker and an incompatible memory minimum.

Three more runs suspend a V1 call on a pending GET. The runner supplies
a mocked response after a successful KEEP, after reinstall or after a
busy guard refuses KEEP. The callback reports the executing generation.
Both modules deliberately use the same callback table slots. This test
does not show that arbitrary binaries can interpret old callbacks. The
probe uses small Wasm32 fixtures independently of the SDK runtime.
