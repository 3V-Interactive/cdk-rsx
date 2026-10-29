# Optional trusted encoding for IC Wire

Prepared against `dragginzgame/ic-wire` main `15c8b7ac881c008b2af0bd2c3d79502605a36d0d`
(version 0.7.21). The requested `infu/ic-wire` mirror was at `c748379325266d7fa614fefee9d745eb4a88acca`
(version 0.7.18), missing the SDK helper APIs already in the published release.
No issue, PR, remote write or release has been sent.

The SDK serializes generated, already-live Rust values, including saved workflow
payloads. Unconditionally sizing those values walks Serialize twice; the input
allocation ledger also charges memory the application already owns. Keep both
policies available without forcing them on trusted producers. Keep inbound
decoding admission unchanged.

The attached patch adds independent `EncodeOptions { preflight,
account_input_memory }` switches. Existing API defaults retain both policies.
The explicit `TRUSTED` option serializes once while retaining encoded-byte,
node/depth and fallible output-allocation bounds. Scratch spills without
serializing again. Only successful complete output is published, and scoped
owned values are dropped before the consumer. No unsafe code, alternate format
or fallback reader is added. `u64(128)` still encodes as `80 01`.

Focused runtime tests pass on the exact runtime source using an isolated manifest
that omits unrelated upstream IC qualification dependencies: 87 tests. The SDK
consumer has 111 passing focused tests/doctests, including five allocator-failure
and no-allocation checks. These are not a full upstream-workspace CI claim.

See the accompanying experiment report for actual IC measurements and limitations.
