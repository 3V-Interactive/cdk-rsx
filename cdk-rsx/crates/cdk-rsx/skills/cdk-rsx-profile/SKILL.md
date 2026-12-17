---
name: cdk-rsx-profile
description: Profile and optimize CDK RSX canisters in local PocketIC with rsx-profiler. Use for instruction and memory costs, source attribution, and matched baseline and candidate measurements.
---

# Profile a CDK RSX application

Use `cdk-rsx docs cdk-rsx docs/profiling.md` to find the profiler download,
source build, and capture commands.

1. Define the cost you want to explain and the app result that must stay
   correct. Build and install the exact prepared Wasm locally. Populate state
   and drive the same user operation through the generated client. Record the
   completed work, state size, and app and profiler artifact hashes.
2. Run `pocket-ic explain` on the RSX profiler binary you will launch. Read
   its `profiling_tools` section and use `explain --rule RULE_ID` for one charge.
   The viewer's `/llms.txt` describes its JSON routes and MCP tools at `/mcp`.
   Run `pocket-ic profile explain` for whole-system capture definitions.
3. Use a canister instruction profile for Wasm, system API and memory charges.
   Use page tracing for accessed and dirty regions. Add byte masks or
   before-and-after snapshots when the exact memory range matters. Use a
   separate whole-system profile for host CPU, memory, or scheduler activity.
   Select the actual instance, principal, and a bounded execution window.
4. Read the capture summary first. Check coverage, drops, truncation, and
   whether callbacks or timers fell outside the window. Save raw evidence
   locally. Attribute hot code with the exact installed Wasm and the canonical
   `cdk-rsx build --debug-artifacts` output. See **Rank charges and resolve source**
   in the linked SDK measurement guide.
5. Change one measured cause and replay the baseline and candidate against
   equivalent populated state, workload, limits, and observer settings. Check
   outcomes, completed work, instructions, latency, and memory with the same
   units. For reducer changes match the recording policy, replay protection,
   index maintenance and counts of accepted and refused actions. Include
   realistic range scans or batch sizes. Run an ordinary measurement too
   when detailed tracing could affect timing. Rehearse supported KEEP
   with `cdk-rsx-app-evolution` if the change
   affects a retained contract.

Record which costs improved, the evidence for why, and any capture limits that
affect the conclusion.
