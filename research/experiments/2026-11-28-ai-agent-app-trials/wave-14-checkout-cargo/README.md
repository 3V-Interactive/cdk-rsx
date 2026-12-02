# Wave 14 · SDK checkout and Cargo onboarding

Each pair gets the same business brief. One agent starts from the public GitHub
checkout. The other starts from the published Cargo quickstart and discovers the
resolved crate guides, skills, and source through the installed CLI.

- [Neighborhood Tool Library](tool-library.md)
- [Community Event Permits](event-permits.md)
- [Town Scan Archive](scan-archive.md)

[Results, token counts, and trial notes](results.md)

## Comparison method

Use the same tagged SDK revision, host, pinned toolchain, Node, PocketIC,
model, effort, and service tier. Give each agent its own initial work folder,
Cargo and Rustup homes, build target, and npm cache. Supply a working PocketIC
executable to both sides. Start each pair together and alternate launch order.
Run the first two pairs together. Start the third pair when two of the first
trials have handed off.

Checkout agents clone the public GitHub URL and get the SDK from the pinned
checkout. Cargo agents receive the release's pasteable quickstart verbatim and
get SDK inputs from published crates. Both may use the SDK examples available
through their assigned path. Keep application code, generated evidence, and
working notes in their ignored playground/ folders.

Both sides deliver a local prototype, a README with a fresh-install replay
command, and a passing test through the generated client. Score every numbered
business acceptance case after inspecting and replaying the submitted test.
Count a case only when the installed assertions exercise the required policy.
Record any extra features separately. Also record build and verification
results, ease of replay, recovery from failures, and dependency provenance.

Record elapsed time to SDK setup, first application Wasm build, first passing
installed flow, and final handoff. Use the agent session's start and completion
timestamps. Record uncached input, cached input, output and reasoning tokens from provider
telemetry, with reasoning counted within output. The comparison reports
observed usage in tokens and keeps orchestration and compaction effects visible.
Keep raw session and app evidence outside Git. Three pairs support a
descriptive comparison of these workflows.
