# C Tripwire callback qualification

All 15 actual IC callback checks passed on frozen Newstack
`94bee885419e5d5714535d68dd4c049a7af51f8d` with SDK
`af763c1a6139333a26ba8edb023b2a4466843fad`. The fresh callback fixture used
`--features tripwire`, the u16 owned inline reply and C's optional source-borrow
hook. No source, runner, model or build-helper correction was needed. Both source
worktrees remained clean after the run.

The exact fixture Wasm is 1,637,003 bytes, SHA-256
`e50068065e058e53d13535a0d67e7cc6c6075af7c36ba5036be42ab1040d78f9`.
The runner verified all 1,000 recorded build input/output hashes before install
and used the original PocketIC 16.1.0 executable
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
Its unmodified runner SHA-256 is
`205dea364764a3017c897d84e54db8ea7631b244e6f76b0defc3d172e1877e1f`.
The raw result `actual-ic.json` SHA-256 is
`d6fe585b4370d95a8d7971fa16b4e09f67290238b75a0006bb5c81b531789596`.

The gate checked genuine reject certainty, inline ACK callback rollback and
cleanup, malformed/oversized ACK handling, exact retry bytes without duplicate
dispatch, cycle preflight and response-size classification, native/handler
uncertainty and accounting, active-work KEEP barriers, explicit reconciliation,
drained KEEP and fresh post-upgrade operations. Final active, callback-unit,
permit, pending, logical and physical counts were all zero. No failure file was
produced.

The canonical build completed with unchanged source, using the exclusive warm
target. Native compilation took 28.62 seconds; Wasm compilation took 27.33
seconds. The target lease was returned immediately after canonical packaging,
before running the server. The run unset RRT_PIC_SERVER_URL and used only its
own `/dev/shm/twr2ccbpic` state. Its observed owned server PID 2174347 used port
44297 and shut down normally. No owned process or state child remained after
the run. It was separate from the full C benchmark server.

All 22 canonical bundle files are archived byte-for-byte in `artifacts/`,
including the complete source archive, raw/prepared Wasm, native tool, policy and
compiler receipts, generated Wire metadata/runtime and hashes. The launch,
server observation, full build/run logs and raw result are adjacent. `receipt.json`
records original and archived file hashes and cleanup evidence. Original
absolute paths inside canonical receipts remain preserved and are not presented
as a fresh build from an archived location.

This is actual behavior/recovery qualification of the C fixture. It excludes
SYS_UNKNOWN timing, call_perform failure, pre-first-poll cancellation,
delivery-tail bounds and financial application accounting, as stated by the
runner. It does not establish a Heavy16 performance result or Wasm allocation
class measurements.
