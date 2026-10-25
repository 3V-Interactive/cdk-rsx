# Combined scheduler and completion qualification

Main commit `a356adfa` combines the scheduler retry/KEEP fixture and the
completion mapper/late-reply fixture. Both features were compiled together with
the pinned toolchain and canonical content-fresh build; the source guard reports
no changed inputs. The build took 118.12 seconds.

Both actual IC scripts passed on the same Wasm
`fc5f24a1dc2f640dc25d6fdba2a92ff2a96820c661dfde34c67469079262c49d`.
Their reports and exact scripts are stored here, together with the canonical
build metadata, compressed build log and source inventory. Each script created
and deleted its own PocketIC instance on the shared pinned server.

The scheduler tests cover queue and node rollback, successful retry before
reconstruction, preservation of a fired continuation and a future absolute
deadline through KEEP, and eventual timer completion. The completion tests cover
non-consuming invalid targets, mapper traps, successful replay of the original
mailbox exactly once, unresolved timeout identities, and a late positive reply
after KEEP without a replacement request. These establish the resolved fixture
merge, not a new performance measurement or minimal-runtime qualification.

The ordinary Heavy16 performance result remains the independently reviewed
[312.052B-instruction completion candidate](../completion-review.md).
