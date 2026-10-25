# Terminal migration preflight parity

Correctness commit `f28522f5bc44cff4522c07dd77b4198025a28f84` closes the defensive
gap identified in `takt-terminal-node-ownership-2026-10-19.md`. Motoko
`src/Migration.mo:469` rejects a succeeded/failed source execution if its node
map still contains unfinished nodes; Rust previously converted the terminal
status and silently omitted those nodes from the destination.

Rust now checks terminal map emptiness during preflight and returns the same
Input error text, `Terminal execution still contains unfinished nodes`. The
check follows existing input/status/result conversion and bound errors, matching
the Motoko precedence, and precedes destination construction. It uses the
collection's constant-size emptiness check. No ordinary engine transition,
source layout, owning edge, cleanup or benchmark work changes.

The regression constructs a genuine waiting execution, then privately marks its
status succeeded or failed while leaving that node and absolute wake attached.
This intentionally inconsistent state has no supported ordinary producer. Both
cases must reject with the exact error, preserve persistent allocation stats,
and retain source input/status/node/data/wake. The test fails against the old
production logic and passes with the guard.

Focused green qualification passes five library tests plus the existing native
migration preflight test, zero failures/ignored. Build time is 45.41s; execution
is under 0.02s. The red build took 47.90s and fails at the expected missing
rejection. An earlier fixture compile failure correctly enforced the vN memory
module requirement; it was fixed in the test fixture before red execution and
is also retained. No unchanged broad suite or IC gate was rerun.

[Compact logs and source receipt](experiments/native-head-engine/evidence/terminal-migration/receipt.json)
record exact commands and green source hash. The red run preceded source-hash
capture, so its unstaged file bytes are not claimed as an independently frozen
artifact. Main selected the separate correctness commit as `f07b7cf7`; this
does not establish any new benchmark performance result.
