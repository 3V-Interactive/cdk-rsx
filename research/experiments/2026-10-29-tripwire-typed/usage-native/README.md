# Maintained RRT typed Tripwire usage

Factory migration `3eca7cfd5c0a43fe8194c9794ff7c42716deb8a5` uses SDK
`b8a844092dc47fa36fc7d3065d0a3fdb03d05c07`. It follows caller-order hardening
`3cb99a84` (cherry-picked as `aa9f6853`) and the producer corpus `5759af8d`,
on combined base `9cdb5bae`.

The 75-case, 4,324-byte [producer corpus](baseline-producer-corpus.json) was
captured from unchanged producers on SDK `4af0ec8`. The unchanged producers
also pass against `b8`; the migrated producers match the same corpus exactly.
The corpus covers Command, identity, Action, every Dispatch outcome, all metric
presence cases and extremes, arbitrary-width Nats, and caller lengths 0/2/29.
Its SHA256 is `6018091a16aabd1d171cd8575969875e13418f65f96c7a4dbb8c383ad55b0bba`.

| Native gate | Passed | Intentionally ignored |
| --- | ---: | ---: |
| Old producers, SDK 4af | 35 | 1 corpus printer |
| Old producers, SDK b8 | 35 | 1 corpus printer |
| Typed producers, SDK b8 | 36 Fourcans + 3 Common | 1 corpus printer |

The [final log](typed-tests-02.log) verifies the existing one-megabyte child
caps, early caller rejection before a value decoder, preserved retry identity
bytes, all seven workflow effect counts, and selected original-source borrowing.
Every Cargo call preserved its source hashes; the final closure has 1,398 input
files. Full locked offline metadata resolves all local manifests inside the
isolated worktree. The first typed test attempt failed on two test-only calls to
the replaced private output helper; its [log](typed-tests.log) is retained.

Bounded typed Some/error builders write into the final parent allocation.
Dispatch success removes its temporary Result buffer; failure removes both Error
and Result buffers. Independent Action/identity Some producers remove their
Command buffer. Prepared Actions continue to reuse their exact saved Command
bytes. These are source counts of output buffers, not measured allocator or IC
instruction results. [The summary](summary.json) records the scope and hashes;
the [source patch](usage-migration.patch) contains the complete migration.

Opaque magnitudes, route-selected values, packed caller/value tails and block sequences without
a count prefix remain bytes. Coordination contracts were reviewed:
they are already flat, and regrouping them would change bytes. Published host
metadata remains primitive-only. No workflow JSON, generated Rust, Reactor row,
persisted layout, storage or allocator algorithm changed.

Actual canonical/full-workload instruction, latency and page qualification is
owned by the parent run and remains pending here. This evidence contains no
Wasm or executable duplicate and no ephemeral artifact symlink.

## Callsite disposition

The [frozen source patch](usage-migration.patch) and [byte-equality receipt](summary.json)
record the exact migration. Source links below refer to maintained paths, with
line anchors from the frozen commit.

| Existing callsite | Disposition |
| --- | --- |
| `encode_command_option(Some)` | [PresentCommandMessage.command](../../../../rrt/bench/fourcans/src/protocol.rs#L232) is `Nested<CommandMessage, 1_000_000>`; child Args write directly into the final identity. None retains its truly empty span. |
| `ActionRef::tripwire_encode(Some)` | [ActionWithCommandMessage.command](../../../../rrt/bench/fourcans/src/protocol.rs#L261) uses the same bounded Nested contract; no intermediate Command Vec. |
| `DispatchOutput::tripwire_encode(Err)` | [FailedDispatchResultMessage.error](../../../../rrt/bench/fourcans/src/protocol.rs#L456) is `Nested<DispatchErrorMessage, 1_000_000>`; both Error and Result write into the final reply. |
| `Action::tripwire_decode` | [read_command](../../../../rrt/bench/fourcans/src/protocol.rs#L192) consumes the selected exact child window. Its formal optional span remains Bytes because None is empty. |
| Dispatch full and numeric readers | [read_result/read_error](../../../../rrt/bench/fourcans/src/protocol.rs#L414) and [dispatch_reply_numbers](../../../../rrt/bench/fourcans/src/protocol.rs#L637) open known selected children without local Source adapters or full-frame copying. |
| `with_output` | [Known metrics bodies](../../../../rrt/bench/fourcans/src/protocol.rs#L570) open original windows directly; caller validation precedes the value callback. |
| Observe full and stack producers | [NaturalValue Args](../../../../rrt/crates/cdk-rsx-common/src/tripwire/mod.rs#L78) reuse the shared raw-magnitude contract inside the [final output writer](../../../../rrt/bench/fourcans/src/protocol.rs#L499). |
| Prepared Action path | [encode_prepared_action](../../../../rrt/bench/fourcans/src/protocol.rs#L303) still copies the exact saved identity bytes without serializing them again. |
| Common `tripwire::nested` | [Removed](usage-migration.patch), including its fallback whole-child Vec copy. The [replacement test](../../../../rrt/crates/cdk-rsx-common/src/tripwire/mod.rs#L178) borrows the original payload; custom sources read two fixed headers and only the selected three-byte range. |
| Common test `Envelope.selected` | Uses `Nested<Selected>`; this is the only additional Nested declaration in the owned test scope. |
| Coordination Topic/ChildRequest/Notice/Event/EventAddress | Already flat records. Their remaining bytes carry arbitrary topic keys, workflow inputs or event payloads; no known nested frame was guessed. |
| Scheduled block references | Existing packed u64 sequence has no count prefix. A List conversion would alter bytes, so its bounded specialized reader remains. |
| Host ingress/header/output metadata | Remains primitive-only. Internal typed Some/error carriers do not require a second recursive host codec. |

No legacy fallback, runtime schema registry or workflow/generated-source edit was
introduced. IC source review accepted the frozen change; actual full-workload
regression qualification remains the parent's separate gate.
