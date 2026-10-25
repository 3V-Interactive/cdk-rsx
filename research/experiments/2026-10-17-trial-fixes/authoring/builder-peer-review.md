**Read-only review of the implemented builder, 2026-10-17.**

Reviewed frozen `ver1/tools/build-app.py` SHA-256
`98113deb8bbd00d43fd62382690feec3859c5da63241c2b2c98495878cf4aead`, its focused
unit/concurrency tests and updated build guidance. No builder files were edited
and no builder tests or builds were run by this reviewer. The builder's freeze
receipt reports 34 passing focused tests; real integration and actual compiler
FD-forwarding observation remain parent/IC qualification work.

No remaining concrete defect was identified within the documented protocol for
cooperating writers and fixed application/SDK inputs. The implementation covers
both reproduced races: Cargo raw-path substitution and same-name publication
even when target directories differ.

The destination gate starts before marker invalidation. Tool metadata identifies
all selected root library/bin output gates; those share the same library-key
registry as applications. The tool is byte-copied privately before application
ownership starts. Tool gates are never reacquired under the application gate,
so the previously identified legal `cdk_rsx_wasm` library collision does not
introduce a lock cycle. Unrelated libraries retain independent application phases.

The application gate covers native artifact reads, descriptor linking/execution,
Wasm output reads and preparation. Matching feature JSON is still checked, but is
no longer used as proof of mutable file identity. Validation operates on unique
same-filesystem staging. Only the six validated artifacts are renamed into the
destination, followed by an atomic marker rename; failures cannot recreate a
marker behind another writer.

`locked()` sorts/deduplicates gate paths and closes its own descriptors without
calling `LOCK_UN` or unlinking the inode. This preserves a lock still referenced
by an inherited open file description. `execute()` passes applicable descriptors
to command processes and, on caught cancellation, kills their process group and
waits for the direct child before lock scope exits. Tests exercise direct fake
writers under SIGKILL and a simulated compiler descendant under cancellation.
They intentionally forward inherited FDs; this is not newly measured evidence of
the real Cargo/rustc descendant chain. The separate real observation remains
explicit in the builder freeze receipt and was communicated to the IC peer.

The build guidance correctly distinguishes completion from an atomic multi-file
snapshot for unlocked readers. Existing names can be replaced after a successful
call. Consumers needing a consistent set must wait for writers, share destination
ownership or snapshot an immutable generation. Bare Cargo, source edits and
arbitrary external writers are outside these advisory locks. Source hashing is
not presented as an immutable source snapshot. The concurrency suite is included
in normal builder tests through `load_tests`.

This change coordinates host files; it does not alter runtime upgrade ownership.
Every root/child/nested converter still reads only its own frozen memory and
delegates opaque children through their owning converter. No new canister
runtime check or cross-owner conversion dependency follows from the builder fix.
