# Takt completed-result retention order

This correctness fix is independent of the NativeMap experiment. The original
Motoko Engine at `b7d4291088472309775676a0e7ffaa1da9ce421d`,
`src/Engine.mo:253–266`, makes room among previously completed results before
inserting the current completion, then schedules its expiry. Engine.mo SHA256 is
`1b86aa44161a4e8cabaed3b51e84d28a6e009d8569ac841bd4ba465563711209`.
The [behavior-review](behavior-review/takt-and-apps.md) needs this additional
out-of-order completion case, beyond successful-count comparisons.

RSX previously inserted the current execution first, then popped the smallest
result ID. With capacity one, admit older ID0 and newer ID1; finish ID1 at10,
then ID0 at20. RSX popped the current ID0 result index. Its saved head still said
Running until the captured final setter, so forget_inner refused removal. Both
terminal heads remained visible and the prior result's expiry110 remained first.
This was not a demonstrated self-eviction or a NativeMap issue.

The minimal change follows Motoko: remove the minimum prior completed result
when at capacity, insert the new completion, then schedule its expiry. The fresh
regression fails against the unchanged Cell runtime and passes after the fix.
It checks exact results/timestamps, one retained execution, cancellation of the
prior expiry, the current expiry120 and query boundary, pending/logical/physical
counts, successful-completion metrics, reopen, and bounded reclamation to the
initial resources. The first compile attempt had a test-only missing v1/actor
declaration; that harness error is archived separately from the real negative.

[Qualification evidence](qualification/result-retention-order/) records the
16-job exclusive-target content-mode source, complete logs and source excerpt.
Negative runtime is exact `e757e488` (Takt runtime unchanged from3a2c1606);
positive runtime changes only this retention block. No NativeMap Takt adoption,
actual IC run or performance claim is included. The test can be run unchanged
against the NativeMap child to qualify that representation separately.
