# Actual compatibility qualification evidence

2026-10-28. Independent reviewer `/root/kernel_ic_review`. Read-only receipt,
source/archive, inventory and log reconciliation. No builds, product commands,
tests, server operations or additional LLVM execution. Prior frozen design/source
reviews remain unchanged; this note supersedes their pending-runtime status only
for the exact pair below. Detailed hashes and joins are in `actual-evidence.json`.

**No blocker found for approving this exact experiment-only qualification.**
Actual old→new→old with writes in both directions passes. All three independent
rejection roles and both update/late-restoration traps behave as required. The
product default registry remains empty. Experiment registry approval and a normal
approved build in the third clone C are still pending separate receipts.

## Exact qualification and provenance

Campaign: `/dev/shm/newstack-compat-qualification-20261028`.

- `run/qualification.json`: SHA256
  `aabadd5834c0a074f3e51cdb68b2693dae103d2d9c5014cdb279412b11d4f911`,
  status `passed`.
- `run/ic-0.json`: SHA256
  `ef0259d129e1ca435bb6c8a6a5a00b44c5ad0481c6520d39881b8de7798bfd48`,
  status `passed`, all eight exact required checks true.
- `plan/plan.json`: SHA256
  `518cd9649d6c78751d2bdbfa9e7bedc00ee7598e7a7b4cefd4173bc2b6b41aaa`.
- `plan/aliases.json`: SHA256
  `7663f7d49b6d53775e1fb04a02a7ed9694aa111765b983697330c3c5d822ac3d`,
  exactly the two changed scopes; no owner/physical/root-digest alias.

Independently rehashed 3,375 unique physical paths, including every one of the
2,894 frozen run input records, all six canonical role manifests/outputs and all
six complete source archives; also the two preliminary R2/R3 metadata bundles.
Source-before lists equal their manifests, every archived base64 body matches its
length/hash, archives resolve to the exact recorded source maps, and completion
markers name exactly the final outputs plus manifest. All live frozen source
inputs still match their receipts. No old artifact was rebuilt or relabelled.

| Artifact role | Complete prepared Wasm SHA256 | Source records |
| --- | --- | ---: |
| baseline | `2adb07e8eb5381a7c63fa02868ace5c52a1ec3df24135c71c4e9efd70a4491f0` | 486 |
| unqualified | `ce9fcb0dc8a30a0bc000ab7f6e71f360fd44860fae01727e967ffd133fa061c9` | 486 |
| candidate | `792fe56679c55fd2000452a72b6b12e839e32fae49c0e5137c591db20ad44da8` | 487 |
| layout | `d9ff26f7e4031039e015bee84ae789e579180f171b15bb0f1c8736bca20dd9d2` | 487 |
| meaning | `0fb3d177ea4ce679e001ab810f2de18895df13b33acf02686f4fd097e5dfcba3` | 487 |
| trap | `ecac58d1d027df03d9332dbda9e6c864b47ea050aaf5fdaf38d08457fd8c1d01` | 487 |

All six complete Wasm hashes are distinct. The frozen runner verifies each
canonical artifact and sends those exact bytes through management install/KEEP;
role/stage hashes in its typed result match the qualification report. All use
wasm64, identical public Wire interfaces, no features, the same target geometry,
compiler/toolchain/rustflags/profile and locked dependency graphs. Complete Cargo
metadata becomes identical after replacing only the old/new fixture root paths.

The old SDK is `84bfeb47f509230d073338d75b64bf7e91497359`; raw candidate SDK is
`babd5999c0cffce868fbbd2541b264351cf6fa9d`. The entire old/raw-candidate source
closure differs in exactly one file/line: the Nyxus helper receiving
`NonNull<u8>` calls `.cast::<u8>()` before `NonNull::slice_from_raw_parts`.
The cast preserves the same thin pointer/provenance and length; it changes no
representation or memory access. The qualified rebuild contains the exact raw
candidate closure plus its staged alias file, without an additional code change.

This is a deliberately synthetic source-compatible demonstration. One changed
scope is `compiler/wasm64-unknown-unknown` because the conservative tooling/ABI
closure includes Nyxus's changed source; the actual compiler/std did not change.
It is **not** a qualification of a second compiler or arbitrary future allocator
optimization. It establishes that the mechanism can preserve this exact
representation/meaning identity after reviewed source changes.

## Actual inventories and target admission

Each raw/prepared artifact inventory contains the same complete set of 48
scopes. Raw and prepared inventories match in each bundle. The qualified candidate
retains every raw/context pair of the unqualified candidate and emits the old
effective identity for every scope. Exactly two raw source scopes differ from old:
compiler/ABI qualification and Nyxus `ALLOCATOR_POLICY`. The layout/meaning/trap
probes have the exact qualified-candidate SDK inventory; the unqualified role has
the exact raw-candidate inventory. Thus their rejection causes are not confounded
by accidentally missing SDK aliases or changing feature/configuration contexts.

Runtime physical, rooted catalog, owner declaration and slot-check source files
are unchanged between the old/new bundles. Both fixture roots explicitly omit
`previous` catalogs or schema conversion. Successful real KEEP therefore exercises
the unchanged actual-target current-catalog check before retained pointers open.
The policy inventories are not claimed to export a complete physical/root graph.

## Real behavior and negative causes

The exact frozen server was rehashed from the suite and actual result:
`/dev/shm/newstack-schnorr-radix-r4-20261027/frozen/pocket-ic`, 320,847,376 bytes,
SHA256 `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
This is distinct from dirty local IC source HEAD49a947; source facts are not
presented as a build receipt for that measured binary.

The old artifact first commits 256 Minima and Hylix entries plus a 100,000-byte
blob. Stable physical size is 393,216 bytes. Its snapshot checks every value and
carrier/generation state through the frozen independent formula oracle.

| Check | Observed evidence |
| --- | --- |
| `old_state_populated` | Old artifact hash, 256 entries per collection, earlier committed seed |
| `unqualified_rejected` | Same raw candidate implementation without aliases traps `root catalog rejected` in `__cdk_rsx_memory_abi_admit` |
| `layout_rejected` | Private revision `u64`→`u128` probe traps at that same admission boundary under qualified SDK identities |
| `meaning_rejected` | Fields/features unchanged; explicit owner dependency0xe0→0xe2 probe traps at admission under qualified SDK identities |
| `forward_keep` | Exact distinct new Wasm admits old image, full snapshot and stable bytes preserved |
| `fresh_writes` | New code mutates both engines, retires/reuses generation state and shrinks blob to6,000 bytes; full salt1 oracle passes |
| `trap_rollback` | Update intentionally changes both owners then traps; admitted restoration mutates both then traps in `canister_post_upgrade`; full prior snapshot/stable bytes remain equal |
| `reverse_keep` | Original old Wasm reopens new-written state, writes/allocates salt2 (blob100,000 bytes), then the candidate reopens those fresh old-code writes |

The layout probe also changes the frozen owner declaration source. It proves
combined physical/owner incompatibility is rejected; this result alone does not
identify which digest dimension first differs. The separate meaning probe is
representation-preserving. Neither is a runtime digest bypass or migration.

The failed restoration reaches its intentional post-upgrade trap, unlike the
three admission negatives. Fresh subsequent calls and reverse/forward KEEP remain
usable after failure. The trusted runner asserts exact complete stable images
and logical snapshots after rejection/traps; those full images are not separately
serialized into the small IC result, so this independent pass verifies the frozen
runner/assertions and result binding rather than rehashing a second raw snapshot
archive. Local IC `finish_err` clean-canister restoration supports the old-code
rollback interpretation, including its documented log/accounting caveats.

## Native/tool gates

Rehashed both frozen native logs, their commands, runner/helper inputs and source
closures. Each uses the recorded compiler and adjacent Cargo/host target rather
than ambient PATH, checks source hashes, and runs the full SDK workspace plus the
builder/helper and coordinator gates.

| Frozen source role | Rust test result blocks | Passed | Failed | Ignored | Python tooling | Python coordinator |
| --- | ---:| ---:| ---:| ---:| ---:| ---:|
| Baseline | 122 | 1,023 | 0 | 10 | 12 | 13 |
| Candidate | 122 | 1,023 | 0 | 10 | 12 | 13 |

Rust totals sum unit/integration/doc-test result blocks. Python helper/coordinator
checks are additional; mocked coordinator unit tests are not counted as the real
IC evidence. These are existing executed log results, not reviewer reruns.

## Compiler-used metadata: custom section without the duplicate DATA copy

The early section-name/retention experiment was resolved before these qualified
artifacts were built. Both emitters now use the literal
`icp:private cdk-rsx-compatibility` section name and `#[used(compiler)]`; the pinned
Wasm32/64 flags enable `used_with_arg`. All six role source archives contain those
same emitters and flags. No runtime catalog or owner/physical code was modified
to compensate for metadata handling.

Independently rehashed the complete R2/R3 preliminary bundles and the recorded
`logs/smoke-r3-sections.txt` LLVM report. R2 has four active DATA segments;
R3 has three. R2→R3 `data_end` and startup reset length decrease by31,936 bytes.
The recorded R3 LLVM section report shows a31,937-byte private custom section
still present, while DATA is58,824 bytes and contains only the three ordinary
segments of58,499,256 and41 bytes. This supports the reported removal of the
metadata's duplicate initialized-memory copy while retaining its custom section.
All final six raw/prepared bundles have three active DATA segments and48 scoped
inventory records. No hand-written Wasm parser or new inspector run was used in
this independent review; LLVM output is used only for section/DATA facts.

## Approval/release scope still pending

Primary product `ver1/compatibility/approved.json` was rehashed and is empty, as
are the frozen old/raw-candidate registries. This successful synthetic pair does
not silently approve a production compiler or algorithm class. Root intends to
approve only an experiment registry in a third SDK clone C, then build through
the ordinary default-registry path and test its resulting artifact. Those exact
receipts remain to be reconciled separately. This note is not that approval and
does not imply C was already built or measured.

A shared class remains an explicit reviewed common read/write invariant, not
an automatically proven semantic equivalence theorem. This evidence is bounded
to the exact same-compiler identity-cast pair, wasm64 profile, complete mixed-engine
fixture and eight checked lifecycle behaviors. No old pre-inventory SDK KEEP,
legacy adapter, kernel migration or performance claim is made.
