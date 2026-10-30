# Maintained call trace source check

Checked the numbered path in SDK `5f59c5b6` against the frozen combined source:

- Endpoint setup and Tripwire/raw return selection remain in
  `ver1/crates/cdk-rsx-macros/src/export.rs`.
- Source windows, fixed-area opening, lazy selected reads and their lifetimes
  retain the implementations named by the guide. The selected inline copier
  changes optimizer visibility; its checks and source contract remain intact.
- `StackEncoded<CAPACITY>` is defined in the Tripwire builder module. Generated
  Args call `encode_stack`, which uses its checked prefix publication. The
  existing guide paragraph accurately describes its owned initialized array,
  exact `AsRef<[u8]>` prefix and absence of a heap output allocation.
- `admissions::Input` belongs to the private Fourcans application module. It is
  a transient normalized admission carrier, not an SDK type or persisted schema;
  the generic SDK guide correctly avoids naming it as part of the library API.
- Store access, owner publication, frame completion and executor teardown keep
  the guide's existing source boundaries.

Step 7's codec budget/two-pass description applies to Wire methods. The
[proposed patch](initpath-followup.patch) makes that scope explicit and names
the raw/Tripwire `api::msg_reply` path. It changes only prose and source links,
with no new cost or page claim. It has not been applied to the frozen SDK
worktree; source and artifact audits remain on their original pins.

The parent applied this clarification to main SDK in documentation-only commit
`ca57c29142bb71a427f379d04dbde19eabb5be72`. The frozen patch and runtime receipts
remain on SDK `5f59c5b6`.
