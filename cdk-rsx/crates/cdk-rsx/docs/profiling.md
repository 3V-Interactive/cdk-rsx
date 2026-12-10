# Profile a canister with RSX Profiler

RSX Profiler is a PocketIC build with canister instruction and memory tracing
and whole-system profiling. Run a populated local workload using the same
prepared Wasm and generated Wire client you use for functional tests.
[`rsx-profiler` source and releases](https://github.com/3V-Interactive/rsx-profiler)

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
```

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

Change one measured cause, then repeat the same workload
from equivalent state. Verify outputs and completed work and compare
instructions, latency, and memory. Repeat the ordinary workload to check any
timing change observed in a detailed capture.
[Measurement and source attribution](https://github.com/3V-Interactive/cdk-rsx/blob/main/docs/profiling.md#rank-charges-and-resolve-source)

Install the [`cdk-rsx-profile` skill](../skills/cdk-rsx-profile/SKILL.md) into
your app from the [resolved SDK crate](consumer.md#install-skills-in-the-application).
