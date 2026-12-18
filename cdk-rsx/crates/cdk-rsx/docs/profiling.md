# Profile a canister with RSX Profiler

RSX Profiler is a PocketIC build with canister instruction and memory tracing
and whole-system profiling. Run a populated local workload using the same
prepared Wasm and generated Wire client you use for functional tests.
[`rsx-profiler` source and releases](https://github.com/3V-Interactive/rsx-profiler)

## Choose the workload while designing the feature

Define what a user considers complete. A reservation might finish when the
seat is held or only when the payment peer confirms it. If users see both
milestones, time both. Agree on the priority when faster responses, lower
cost and higher peak capacity compete. Use the traffic and data sizes in
the brief. Label estimates as assumptions and revise them when real usage
becomes available.

Turn the design's success, refusal and recovery paths into a repeatable
workload. For example, seed a booking service with a typical schedule,
repeat with ten times as many past bookings, then have many users race
for one remaining seat. The first pair can expose work that grows with
history. The race must still produce one winner. Include the cost of the
refusals and any recovery after a lost reply.

Once that journey passes its [implementation checks](consumer.md#check-a-user-safety-property),
save the working build as the baseline. Record the prepared Wasm hash,
client, seed, operation order, payload sizes, concurrency and limits.
Capture a normal run before turning on detailed tracing.

## Get the profiler

The `v16.1.0-profiler.1` archive targets Linux x86-64 with glibc 2.39 or
newer. Download the archive, its manifest, and the published checksums from
the public release.
[Release and prerequisites](https://github.com/3V-Interactive/rsx-profiler/releases/tag/v16.1.0-profiler.1)

```sh
profile_dir=$(mktemp -d)
tag=v16.1.0-profiler.1
release="https://github.com/3V-Interactive/rsx-profiler/releases/download/$tag"
mkdir -p "$profile_dir/download" "$profile_dir/profiler"
(
  cd "$profile_dir/download" &&
  curl -fsSLO "$release/$tag-linux-x86_64.tar.gz" &&
  curl -fsSLO "$release/SHA256SUMS" &&
  curl -fsSLO "$release/release-manifest.json" &&
  sha256sum -c SHA256SUMS
) &&
  tar -xzf "$profile_dir/download/$tag-linux-x86_64.tar.gz" -C "$profile_dir/profiler"
profiler_bin="$profile_dir/profiler/bin/pocket-ic-server"
profiler_helper="$profile_dir/profiler/viewer/memory_access_viewer.py"
```

For a source build, use the profiler repository's pinned IC submodule and
toolchain. The build scripts prepare the patched IC tree and build the server.
See the integration guide for the upstream IC build prerequisites and build
receipt. [Source build instructions](https://github.com/3V-Interactive/rsx-profiler/blob/main/docs/integration.md)

```sh
git clone --branch v16.1.0-profiler.1 --recurse-submodules \
  https://github.com/3V-Interactive/rsx-profiler.git
cd rsx-profiler
scripts/refresh-manifest --check &&
  scripts/prepare &&
  scripts/build -- --release
profiler_bin="$PWD/.build/target/release/pocket-ic-server"
profiler_helper="$PWD/profiler/viewer/memory_access_viewer.py"
profile_dir=$(mktemp -d)
```

The binary may be installed under the name `pocket-ic`. Check the executable
you will actually run. A standard PocketIC server can report the same version
string. The profiler's embedded manual lists its tools and charge rules.

```sh
sha256sum "$profiler_bin"
"$profiler_bin" explain --compact | jq '.profiling_tools'
"$profiler_bin" explain --rule ic.memory.heap.access.v1
"$profiler_bin" profile explain
```

## Start a session and choose a capture

Start a dedicated local server in a separate terminal, using the absolute
path to `profiler_bin` from setup. Point the workload driver at the same
server and keep its instance alive through export. Create and seed the app
before starting the profile. Record the actual instance number and canister
principal from the driver. If a port is already in use, choose a different
one and adjust both the driver and capture commands.

```sh
"$profiler_bin" --ip-addr 127.0.0.1 --port 8000 \
  --memory-access-viewer-port 8093 --ttl 300
```

For a Node driver using `@dfinity/pic`, pass `http://127.0.0.1:8000` to
`PocketIc.create` as its server URL.

The viewer's agent guide is at
`http://127.0.0.1:8093/llms.txt`. It documents JSON routes and the MCP endpoint
at `http://127.0.0.1:8093/mcp`. An agent with MCP access can use
`start_profiling`, `get_trace_summary`, and `get_instruction_profile`. The
commands below use the same local APIs from a shell.
[Viewer agent guide](https://github.com/3V-Interactive/rsx-profiler/blob/main/profiler/viewer/agent_guide.md)

| Question | Tool |
| --- | --- |
| Which code, system APIs, and memory regions cost IC instructions? | Canister instruction profile |
| Which heap or stable pages were accessed or dirtied? | Memory trace using the Python helper's `start`, `stop`, and `fetch` |
| Which bytes were read, written, or changed? | Optional `--read-mask` and `--write-mask`, or before-and-after `snapshot` and `image` |
| What host CPU, memory, or scheduler work did the full run use? | `pocket-ic profile` whole-system capture |

### Canister instructions

In the setup terminal, set `instance` and `canister` to the driver's actual
values. Start a bounded profile and then run the target operation from the
driver. Count separate executions for any callbacks or timers you intend
to capture. The example window fits one update and one query.

```sh
viewer=http://127.0.0.1:8093
profile_api="$viewer/api/instances/$instance/canisters/$canister"
curl -fsS "$profile_api/profile" --json '{"max_executions":2}'
```

After the operation completes, stop the profile and inspect the summary.
Export the raw trace while the session is still available. Run this with
`profiler_helper` and `profile_dir` set as in the setup above.

```sh
curl -fsS "$profile_api/stop" --json '{}'
curl -fsS "$profile_api/summary?top=20" > "$profile_dir/summary.json"
python3 "$profiler_helper" fetch --server http://127.0.0.1:8000 \
  --instance "$instance" --canister "$canister" -o "$profile_dir/trace.json"
```

Detailed exports can be large even for short captures. Check the trace's
`truncated`, `dropped_executions`, and `dropped_instructions` fields and each
attempt's availability and outcome before attributing a cost. Keep the report
and raw data with the exact installed Wasm and its build manifest.

### Show a capture in chat

Create a self-contained HTML snapshot from a local export. Use a fresh
output path each time. Pick the input that answers the user's question.

| Input to `cdk-rsx profile view` | Question |
| --- | --- |
| `summary.json` | Which entry points and expensive executions appear in the summary? |
| `trace.json` or `trace.json.gz` | What charges and pages did an execution incur? Use `--focus N` on a trace to select the Nth execution, counting from one. |
| [`source-profile.json`](#attribute-and-optimize) | Which functions account for the largest attributed static and dynamic charges? |

```sh
cdk-rsx profile view "$profile_dir/trace.json" --tab compute --focus 1 \
  --output "$profile_dir/first-turn.html"
```

Choose `--tab executions` to find an expensive turn, `--tab compute`
to explain its instruction charges, or `--tab memory` to inspect accessed
and dirty pages. Select a charge to see what to measure next. For
`--tab functions`, use an export with function attribution. A missing
measurement stays unknown. The display is limited to 64 executions
and 20 functions. Check the coverage notes and underlying export before
generalizing from the selection.

For comparison, set `candidate_dir` to the directory containing a fresh
capture of the same workload from a candidate build. Confirm equivalent
work before interpreting any difference. The files alone cannot identify
the business outcome.

```sh
cdk-rsx profile view "$candidate_dir/trace.json" \
  --baseline "$profile_dir/trace.json" --tab compare \
  --output "$candidate_dir/comparison.html"
```

Review the labels, selected scope and any display limits before sharing.
In T3 Code, pass the absolute file path to `html_preview`, check the output,
then pass the same path to `html_render` with a descriptive title and the
preview's `contentHeight` as the height. This shows the capture in the conversation
without a running viewer. In other clients, link the local HTML and give
the key observation in text. Keep raw traces, source archives and memory
snapshots private.

### Whole-system resources

For a workload that uses the running server, start a named recording and keep
its run ID.

```sh
server=http://127.0.0.1:8000
"$profiler_bin" profile start --server "$server" --name app-baseline \
  > "$profile_dir/system-start.json"
run=$(jq -er '.run_id' "$profile_dir/system-start.json")
```

Run the workload, then stop and export the recording.

```sh
"$profiler_bin" profile stop --server "$server" --run "$run"
"$profiler_bin" profile export --server "$server" --run "$run" \
  --output "$profile_dir/run.icprofile"
"$profiler_bin" profile summary --input "$profile_dir/run.icprofile"
cdk-rsx profile view "$profile_dir/run.icprofile" --system --tab overview \
  --output "$profile_dir/system.html"
```

Select a component in the timeline to inspect its captured spans. Open
`--tab components` to compare exclusive CPU time. Concurrent spans may
overlap. Their sum cannot tell you elapsed time. The view shows up to
128 components ranked by exclusive CPU and samples up to 128 spans per
component. Review dropped events and samples before interpreting gaps.

When the profiler retained scheduler rounds, use `--tab rounds` on the
bundle or export just the rounds of interest.

```sh
"$profiler_bin" profile rounds --input "$profile_dir/run.icprofile" \
  --query '{"limit":48,"round_details":true}' --output "$profile_dir/rounds.json"
cdk-rsx profile view "$profile_dir/rounds.json" --system --tab rounds \
  --focus 1 --output "$profile_dir/rounds.html"
```

`--focus 1` selects the first displayed row regardless of its round ID.
The view shows up to 512 rounds and 64 worker entries per round. Worker
detail requires a detailed capture or query. Older exports may have no
rounds. The CLI leaves missing history out. A scheduler instruction budget
does not measure how many requests completed. Check completed operations
and latency with the workload driver. The offline viewer accepts version 1
system exports in plain or gzipped JSON up to 256 MiB expanded.

For a driver that launches its own server, `profile record --duration SECONDS
--output run.icprofile -- COMMAND` observes the command and its descendants.
Match the capture scope and sampling settings across runs. Keep host
observations and canister instruction charges in their own units.

## Attribute and optimize

Use the complete execution totals first. Build with `--debug-artifacts` and
`--archive-sources` before capturing when you need exact source snippets.
Keep the completed artifact directory and the exported trace together. Make
`llvm-symbolizer`, `llvm-readobj`, and either `c++filt` or `llvm-cxxfilt`
available on `PATH`.

```sh
cdk-rsx profile symbolize \
  --artifact /absolute/path/to/app.manifest.json \
  --trace /absolute/path/to/trace.json.gz \
  --output /absolute/path/to/source-profile.json
```

Check the full ledger before acting on an expensive function. A charge
can include memory, system calls or a prepaid block. Inspect missing
attribution and unexplained charges. A source location identifies a
boundary and may span several operations.
[Measurement and source attribution](../../../../docs/profiling.md#rank-charges-and-resolve-source)

## Run a few measured passes

1. **Find a cost worth changing.** Rank the charges on the complete path,
   including peers and callbacks. For example, if seat lookup walks past
   bookings, try an indexed lookup. Include index maintenance in writes
   and cancellations. Keep the original bounds, replay and authorization.
2. **Check the candidate.** Rebuild, rerun affected proofs and native tests,
   then repeat the installed scenarios including refusals and recovery.
   Rehearse a populated upgrade for supported retained state. Replay the
   baseline and candidate from equivalent state with the same inputs,
   window and observer settings. Repeat ordinary runs, alternating their
   order. Record sample counts and variation.
3. **Retest at scale.** Try the larger population and burst again. A new
   index may reduce lookup cost while increasing memory or delaying writes.
   Let the next measured bottleneck guide another pass. Keep the best
   verified build and compare it with the original. Stop when targets are
   met, the difference disappears in repeated runs or further improvements
   require changing the approved behavior.

| What the user wants to know | What to measure for each load |
| --- | --- |
| How long do I wait? | Use a monotonic client clock from submission through the promised outcome in ordinary runs. Give p50 and p95 with sample size, separate success and refusal, and count timeouts and unfinished work. |
| Can we keep up with demand? | Count completed business operations per elapsed second. Give offered load, queue growth, retries and refusals alongside it. State the measurement and drain windows. |
| What does it cost? | Keep total replicated instructions and completed work together. Divide by completions only when nonzero. Record query costs separately. Report cycle debits only from a matching measured workload, accounting for transfers and refunds. |
| What grows with use? | Report heap and stable capacity changes separately, plus log size, outstanding work and any deferred cleanup. Check that later operations still make progress. |

Show both improvements and regressions against the agreed priorities.
If fewer requests finish, report the capacity difference and run a matched
amount of work before claiming lower cost. PocketIC timings describe the
local setup. Instruction counts and trace timestamps alone cannot establish
latency, throughput or cycle prices on a live network.

The [`cdk-rsx-profile` skill](../skills/cdk-rsx-profile/SKILL.md) ships with
the [app skills](consumer.md#install-skills-in-the-application).
