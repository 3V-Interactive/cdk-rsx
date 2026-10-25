# Actual-query binding-cache control

This isolated fixture compares commit `c2ae4fa` with the selected bound-field-cache candidate using identical fixture source and canonical compiler paths. It does not modify ordinary benchmark workloads. Sources are prepared for review; no execution result is implied.

The root only attaches and binds a Probe module. Probe owns three scalar fields, a Cell handle and an opaque child module. Startup does not read Probe fields. Each measured actual query brackets one `root::read` with performance counter 0. The main workload reads the three scalars and the referenced Cell value twice. Separate controls read one scalar or black-box one generated Cell handle projection without reading its payload, for both long-lived and dynamically bound services. The handle-only result is a success marker, not its identity; an untimed multi-field query subsequently verifies the exact referenced value. This is two-pass multi-field access: a cold query includes first-pass misses and possible second-pass cache hits, not a pure single-field miss measurement. Candid decoding/reply encoding are outside the interval. Every query carries a unique nonce, decoded outside the interval, to prevent replica response-cache reuse.

| Scenario | Preparation outside measured query | Expected values per pass |
|---|---|---|
| Cold queries | Fresh install, no field warmup |11,22,33,44 |
| Warm binding | Update reads fields, preserving allowed transient cache fills |11,22,33,44 |
| Scalar replacement | Warm, then setters only |101,102,103,44 |
| Handle replacement | Warm, then replace Cell handle without getter afterward |11,22,33,204 |
| Cell mutation | Warm, then change Cell value without replacing handle |11,22,33,404 |
| Dynamic child | Fresh install; fetch attachment and bind Child inside each query |101,102,103,104 |
| Cold scalar / handle | Fresh install; exactly one generated field getter |11 / success marker |
| Dynamic scalar / handle | Fresh install; bind Child per query, exactly one child field getter |101 / success marker |

Each scenario uses a fresh canister and three consecutive actual queries. These repetitions deliberately share the same committed state; they are not three independent installations. Query-created cache fills must discard, while a preceding update may preserve fills. Exact returned values, unchanged stable bytes and unchanged physical capacities are checked after each query. Ten scenarios × three queries × two placements × two variants produce 120 observations and 20 matched rows.

A separate lifecycle canister warms its binding, replaces scalar and handle fields and reads them inside one write scope, then traps after finalization. The host verifies exact old values, stable bytes and physical capacities; a retry writes different values at the restored revision. Same-contract KEEP then rebuilds transient bindings, preserves the values and permits another replacement. This is not a type-changing upgrade, a full retained-memory-image comparison or an end-to-end query latency measurement. Existing broader SDK qualification retains those separate claims.

Build only within the measurement owner's canonical source/target grant:

```sh
export RSX_ACCESS_QUALIFICATION_OUT="$PWD/research/artifacts/2026-10-17-round4/access-qualification"
# The owner restores exact c2ae4fa canonical inputs first.
bash research/experiments/2026-10-17-round4/access-qualification/build-control.sh
# The owner restores reviewed selected inputs next.
bash research/experiments/2026-10-17-round4/access-qualification/build.sh
python3 research/experiments/2026-10-17-round4/access-qualification/run.py
python3 research/experiments/2026-10-17-round4/access-qualification/summarize.py
```

Both builds use the same script, fixture path, release profile, pinned toolchain and wasm64 transformer. Baseline sources are asserted before and after its canonical build, then archived as evidence; those copies are never compiler inputs. The selected build also archives sources. Both source/artifact manifests and all four compiler closures are verified, and four owned PocketIC workers use the established cleanup helper. Failed attempts retain their receipts.
