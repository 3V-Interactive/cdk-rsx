# Bounded sequence affinity experiment

This source-only candidate refines the separately preserved
[universal affinity experiment](../sequence-affinity/README.md). Production is
unchanged pending qualification and explicit integration. Its 358 copied source
and crate-documentation inputs were verified before editing; manifests record
the exact delta. Build caches and previously measured artifacts were not copied.

The sequence engine places a radix node in the chunk's allocation class only
when its compiled chunk payload is between 256 and 512 bytes inclusive. Otherwise
the node requests its compact 256-byte class. Its logical radix payload remains
256 bytes in every case. This is an internal allocation profile, with no runtime
application option, new persisted identity or change to sequence semantics.

The chunk layout is `16 + 32 * slot_width`. Thus `u64` selects 272 bytes and a
fixed 15-byte object selects 496; a fixed 16-byte object or external-value slot
selects a 528-byte chunk and retains a separate 256-byte index class. Zero-width,
tiny and wide representations also retain compact index nodes. The profile
limits padding and avoids the universal candidate's wide-directory scattering.

All 42 existing sequence tests pass. The six built `u64` Wasms differ from the
universal-candidate artifacts, so those earlier IC measurements cannot be reused
as this candidate's results. Fresh IC qualification is required and is being run.
Native footprint/indexed-read fixtures cover both sides of each eligibility
boundary: 7/8-byte and 15/16-byte objects, alongside wide and external values.
Native range observations are separate from IC instruction costs.

No claim is made that affinity wins at every cold read position or removes the
separately observed drained-reuse penalty. The universal candidate's wide-value
regression and measured limits remain recorded in its own evidence.
