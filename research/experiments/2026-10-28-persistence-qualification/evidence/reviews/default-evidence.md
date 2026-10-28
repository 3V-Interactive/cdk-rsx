# Default approved-registry build: independent evidence review

2026-10-28. Reviewer `/root/kernel_ic_review`. Read-only reconciliation of clone C,
its experiment registry and separate actual IC gate. No builds, product commands,
server operations or reviewer test reruns. Earlier frozen review/qualification
files were left unchanged. Exact receipts are in `default-evidence.json`.

**PASS: no blocker found in this phase.** Ordinary canonical build C consumes the
approved experiment index, preserves all 48 qualified policy rows/context and
passes its own eight-check old→new→old lifecycle. Its whole Wasm differs from the
provisional B artifact; no byte-equality or reused C-execution claim is made.
Primary product registry remains empty. Performance is outside this receipt.

## Default build and exact source closure

- Approval proof: `/dev/shm/newstack-compat-qualification-20261028/default-approval-proof.json`,
  SHA256 `56501ff45e97e2e564f4294d83eee90398bcc06c58f822796cd1ef13d7764fe7`.
- Normal C manifest: `artifacts/approved-default/composition.manifest.json`,
  SHA256 `241086171120d9c128b2897f984c392b3153b450ed2db8a66c3e4ef3376d4034`.
- Normal C Wasm: 427,209 bytes, SHA256
  `661bf073c0ce7a5657f23c20a934618a0e64dc64010d34759f583f47b01325eb`.
- Original qualified B Wasm remains SHA256
  `792fe56679c55fd2000452a72b6b12e839e32fae49c0e5137c591db20ad44da8`.

Rehashed C's complete 490-source/16-output canonical bundle and source archive,
source-before mapping, compiler/toolchain/flags, completion marker and generated
Wire/runtime outputs. Raw/prepared inventories agree. All 48 **complete** rows
(scope, context, raw, effective identity), context facts, tooling facts, alias
payload/hash and selected profile equal provisional B exactly. Normal status is
`approved`, the receipt has no candidate-selection field, and its selected registry
is C's ordinary `ver1/compatibility/approved.json`. The normal build log contains
no `--compatibility-candidate` selection.

C's actual SDK/application source closure equals B's outside detached registry
material and B's staged alias file. The four extra copied compact record files
and changed approved index are the only approval-data differences. Entire Cargo
metadata/dependency graphs match after relocating physical C/B fixture roots;
public Wire JSON, generated client and both runtime files match byte-for-byte.
The registry is excluded from raw fingerprints while still hashed/tracked in the
canonical source receipt. These observations confirm default selection without
pretending the resulting complete executable equals B.

This phase rehashed 3,783 unique physical paths in its main reconciliation,
including all 2,894 original frozen qualification inputs, plus the two newly
saved execution receipts below. All96 completed output records of the original
six bundles were also rehashed again. No cause is inferred for the whole-Wasm byte
difference and no performance equivalence is inferred from inventory equality.

## Experiment approval and portable records

The active experiment registry is
`/dev/shm/newstack-compat-qualification-20261028/approved/cdk-rsx/ver1/compatibility/approved.json`,
SHA256 `4a6e72f7028451c92ac0fa5cdf797699ea5fb3175a2453f0eec0ed1d1e89f981`.
It contains **one qualification with two alias entries**, compiler/ABI and the
Nyxus allocator leaf. Both keys/identities equal the original reviewed plan.

The approval envelope SHA256 is
`6178d60d28b2622926dabd18da3af2e8e740a554f75c405c2199529da1108a41`.
Its copied qualification is byte-identical to the original passed report
`aabadd5834c0a074f3e51cdb68b2693dae103d2d9c5014cdb279412b11d4f911`.
Its copied review matches `/dev/shm/newstack-compat-qualification-20261028/review.json`, SHA256
`69a3793024753d7f8eb93ed99963004690a70741b829de103149edd7728be692`.
The review binds both exact scope/context/raw/identity rows, explicitly states
unchanged read/write invariants and limits compiler-kind approval to the
conservative closure change caused by the identity cast. It approves no actual
compiler, LLVM or standard-library replacement. All approval evidence references
were rehashed and still match the original exact old/B artifact pair.

The saved actual relocation receipt is
`registry-relocation-proof.json`, SHA256
`7cadf5de5f74975f350e359d75310443a77bb70ab78c694905b2b78883ccfe0b`.
It reports two loaded aliases and exactly five tracked local inputs: index,
aliases, approval, copied qualification and copied review. All five relative paths,
lengths and hashes were independently checked against the relocated copies and
original compact files. No original `/dev/shm` binary/source path is among those
loader inputs. Source review confirms normal registry loading reads compact
attestations; it does not reopen the live qualification evidence. This is not an
OS-level filesystem trace or a claim that all original test artifacts were copied;
full live `verify --qualification` still requires the preserved original evidence.

The saved failed-publication receipt is `rejected-existing-approval.json`, SHA256
`30d058976030311185b993e124f8abbc15cad11c82877af9c6023400e5022dc6`.
Its bad report differs from the real report only by dropping the complete IC gate,
leaving both native gates. Re-executed `approve` returns1 with
`suite gates were dropped or added`. The existing one-qualification index has the
same recorded before/after SHA256 `4a6e72...`, matching its actual current bytes.
This stronger existing-index failure is independently joined. The earlier first
failure against an empty index has no separately serialized before hash and is
not claimed here as independently reconstructed execution evidence.

## Separate actual C lifecycle

`/dev/shm/newstack-compat-qualification-20261028/default-lifecycle.json` is PASS,
SHA256 `0408a0ff114b6ed75c842467da2857a017e394e8fe2211cb61ba36d9be773cb4`.
Its baseline is the original A Wasm
`2adb07e8eb5381a7c63fa02868ace5c52a1ec3df24135c71c4e9efd70a4491f0`;
its candidate is the actual normal C Wasm `661bf073...`, not B. All other negative
artifact roles exactly match the original B-phase roles: layout/meaning/trap keep
the qualified SDK inventory and unqualified keeps the raw candidate inventory. The server is the same frozen 320,847,376-byte PocketIC binary
SHA256 `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.

| Actual C check | Result |
| --- | --- |
| Earlier committed old-state population | PASS |
| Unqualified SDK rejected at root admission | PASS |
| Physical/owner-layout probe rejected at root admission | PASS |
| Meaning-only owner contract rejected at root admission | PASS |
| Old A→ordinary C KEEP preserves snapshot/stable bytes | PASS |
| Fresh writes from ordinary C | PASS |
| Update and admitted-restoration trap rollback | PASS |
| C→original A KEEP, fresh old writes, then A→C again | PASS |

Stage hashes identify A/C/C/A for population, forward KEEP, fresh writes and
reverse KEEP. Rejection errors name `__cdk_rsx_memory_abi_admit` and
`root catalog rejected`; admitted restoration reaches its intentional
`canister_post_upgrade` trap. Reverse stage explicitly records fresh old-code
writes and the final forward re-entry. The separate lifecycle log has exactly the
eight corresponding successful stages. The source retains the complete snapshot,
independent value/blob oracle and full stable-byte comparisons.

The separate `playground/compat-qualification-20261028/default-lifecycle.mjs`
runner differs from the original pinned runner only in three absolute helper
imports and the assertion requiring normal `approved` status. All behavior,
oracle, rejection/rollback and reverse-write tests are unchanged. The original
runner and original report/IC result, suite, artifacts and frozen input hashes
remain unchanged; no successful B evidence was overwritten or relabelled as C.

## What this does and does not establish

This demonstrates portable default-registry consumption of the exact reviewed
component aliases, followed by a separate actual target test of the different C
executable. The original approval envelope still names the exact tested A/B pair;
C's separate lifecycle is additional evidence, not a rewritten coordinator
qualification or whole-binary equality proof. No separate native suite run for C
is claimed; unchanged candidate code/context and the original frozen native gates
remain the native evidence.

Primary product `cdk-rsx/ver1/compatibility/approved.json` was rechecked as empty.
The identity cast and its two aliases remain experiment-only. There is no global
approval of future compiler/allocator changes, semantic equivalence theorem,
old pre-inventory SDK KEEP, migration or legacy adapter. Policy inventories are
not full physical graph reports. Actual no-predecessor KEEP through the unchanged
runtime guard supplies the target admission check.

RRT/RRts guard builds and later performance results are a separate root-owned
scope. This review makes no instruction, latency, page-fee, capacity or throughput
claim for them. Earlier frozen review files were not edited.
