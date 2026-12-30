# Working on verification

Read [README.md](README.md) and the relevant scope under `docs/` first. Root
instructions and the SDK instructions apply to their respective source trees.

Keep active verification specifications, proof source and runners beneath this
directory. Research assessments, historical review notes and experiment findings
belong under root `research/verification/`. Product code remains in `cdk-rsx/`; reusable application benchmark
fixtures remain in `benches/` or `tests/`.

Use the implementation directly where possible. Do not replace its algorithm
with a convenient model and claim that the original is proved. State any model
correspondence, excluded operation, bound, assumed contract or trusted primitive.
Do not hide proof gaps behind assumptions, vacuous preconditions or unchecked
stubs. Check that valid executions are reachable and expected bad cases fail.

Trace a counterexample to a supported execution before changing the SDK.
Fix model or harness errors where they arise. If reachability is unclear,
record the gap. Apply the [SDK bug-fix rules](../AGENTS.md#sdk-bug-fixes)
to confirmed implementation defects.

Keep proof toolchains separate from the pinned production compiler. Avoid runtime
refactoring just to satisfy a verifier. Check erasure, layout and production code
when adding annotations; runtime changes require matched instruction, work,
latency and memory qualification under the normal repository rules.

Invoke Kani only through its runner's isolated environment, including help and
version commands. Its raw launcher can install default tools even for `--help`.
Use `python3 verification/tools/kani.py tool-help` to inspect verifier options.
Do not run setup/update/install from a component worktree or through a shared
tool installation; the integration owner manages immutable tool changes.
Kani-only runs must not source the SDK product compiler environment or call
`rustup which` against a missing product toolchain. For an actual product build,
the integration owner provisions the existing compiler first; set
`RUSTUP_AUTO_INSTALL=0` before loading its environment. An absent compiler is a
setup boundary, not permission for an implicit download.

Commit concise explanations, specifications, harnesses and tool pins. Write
generated solver output, translations, logs and counterexamples to ignored
`tmp/`; summarize useful findings in Markdown. Never commit evidence archives.
