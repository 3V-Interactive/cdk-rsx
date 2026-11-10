# Generated owning fields, batch 12

This lane checks actual emitted `OwnedRecord` split/rebuild code with actual
Hylix `Owners`, `Owned`, `ContextLoan`, provider TLS and natural cleanup. The
finite owning witness has two separately allocated bytes. Arbitrary field
counts and a complete Store/provider lifecycle remain open.

The pinned SDK is `16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`; the factory
baseline is `42653b2b4e98e3f829b4f657b4fdf6cf7b487635`. Product source is unchanged.

## Source and ownership bridge

The [generator](https://github.com/Neutrinomic/cdk-rsx/blob/16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3/ver1/crates/cdk-rsx-collections-derive/src/lib.rs)
constructs fields in declaration order. Its reverse generation fold nests the
first field's `__transfer` outside the second. The
[ownership implementation](https://github.com/Neutrinomic/cdk-rsx/blob/16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3/ver1/crates/cdk-rsx-collections/src/hylix/ownership.rs)
creates a target's pending loan before its constructor runs, and keeps a
consumed source token alive throughout its callback. The
[actual context](https://github.com/Neutrinomic/cdk-rsx/blob/16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3/ver1/crates/cdk-rsx-engine-hylix/src/context.rs)
supplies every loan, epoch, TLS borrow, normal completion fence and Reset.
There is no fabricated loan, replacement destructor or supplied finalizer.

The [runner](../../tools/generated_owners.py) first builds the
[native caller](../../proofs/generated-owners/native/client.rs) against the
original SDK, runs its six tests, and captures the pinned compiler's actual
`cargo rustc --lib -- -Zunpretty=expanded` output. Formal staging authenticates
that same fresh native artifact and selects the exact emitted `PairFields`,
`Pair` methods, derived retirement, `FieldwiseValue` certificate and the empty
record's emitted brand/default/methods. Generated output stays ignored. No
copied expansion is committed, and no target fold is supplied as a trusted
replacement.

`Edge` is an inert raw descriptor. Fresh allocation inside actual `__produce`
is the only owning constructor used. Its explicit `HylixValue::retire` releases
the allocation; ordinary descriptor Drop does nothing. The derived Pair
`HylixValue::retire` body delegates once to each field on successful retirement.
The unsafe empty `FieldwiseValue` marker certifies that fieldwise contract; it
executes no delegation. Unsafe `__produce` and
`__transfer` calls still require that lower ownership contract. A descriptor,
loan count or block identity by itself grants no memory permission.

The formal lower Storage is a caller-owned
[two-slot image](../../proofs/generated-owners/kani/resources.rs), holding two
independent actual `Box<u8>` allocations. It checks live identities and bounds
and naturally deallocates a slot only on explicit retirement. This lawful
bounded Storage seam is distinct from the native caller's actual
`Arena<VecMemory>`. Neither refines all Arena/allocator/storage histories.
The std allocator/compiler/Kani library models remain lower laws. Actual
emitted Edge/Pair Codec implementations are imported, but encoding is not
exercised. The otherwise unchanged Block/scalar Codec leaf policy constants
are supplied as zero arrays; policy/codec refinement is excluded.

## Separate finite contracts

- `loan`: eight assertions and one cover. A resource-free Plain byte checks
  actual `using`, lexical brand, pending creation, source transfer protection,
  natural token/brand cleanup, frame hooks and TLS/epoch reset. Its borrowed
  provider has zero capacity; it supplies no resource-memory theorem.
- `emitted-original`: eight assertions and one cover. Exact uninstrumented
  emitted two-field methods preserve fresh block identities and arbitrary
  initialized bytes through split/rebuild, then naturally retire both Boxes
  once and clear TLS.
- `emitted`: the same eight endpoint assertions plus six phase assertions and
  one cover. [Observers](../../proofs/generated-owners/kani/observations.rs)
  read actual loan state at split source entry, each field's pending callback,
  rebuild pending entry, the first nested transfer and raw-record assembly
  under both nested source tokens. Literal call erasure byte-recovers the
  authenticated emitted method bodies. This is finite two-field observation,
  not a compiler-erasure or arbitrary-arity theorem.
- `partial`: six endpoint assertions, the same six phase assertions and one
  cover. Dropping one split field retires its allocation while the other field
  retains its identity, initialized byte and actual token; later natural
  cleanup retires that neighbor once.
- `empty`: five endpoint assertions, two phase assertions and one cover.
  Actual emitted `PhantomData<&Owners>` brand/default remains present; even a
  zero-field rebuild acquires a pending loan, and split keeps its source loan
  through branded-return construction. Natural cleanup reaches the real fence.
- `raw-negative`: thirteen assertions and one reachable cover. Exactly the
  designated assertion falsely claims that ordinary Drop of a nonowning raw
  descriptor snapshot retires its still-owned live allocation. All other
  obligations must pass; this does not manufacture a second owner.

The observer inventory independently permits only one assertion containing
`fixture_loans()` and `check_no_loans()` reads per helper. Additional items,
loan creation, retirement, allocation, frame mutation or callback replacement
are rejected. These observations never supply missing protection. Runtime
memory checks and the affine moves of actual owners remain separate evidence.

Three canonical admission controls remove pending construction, substitute
an already-consumed field in emitted reconstruction, or remove a phase
observation. Each exact resealed mutation must be rejected by independently
reconstructed staging. The last control is named `erasure` for selection; it
is source admission, not Creusot/compiler-erasure verification.

The six separate native cases cover actual Arena-backed Pair roundtrip,
selective field retirement/live neighbor, nested/empty records, forgotten
field refusal, caught partial reconstruction panic, and retirement error.
Failure tests deliberately leave a loan or native quarantine; subsequent
normal entry is refused. They perform no image restoration and do not infer
IC rollback from caught native unwind. Full-image restoration and the IC's
transaction boundary remain external assumptions.

## Reproduction and admission

Run `RUSTUP_AUTO_INSTALL=0 python3 -B verification/tools/generated_owners.py all`
from this worktree. Kani keeps default safety/undefined-function/unwind checks,
global unwind four and the ordinary 90-second per-harness cap. Native uses the
preprovisioned pinned SDK compiler and private offline Cargo home. Both child
environments are fixed dictionaries; no ambient allowlist values are inherited.
The native six-test cohort, uninstrumented proof and observed proofs have
separate outputs and obligation populations.

Receipts bind clean factory/SDK identities before tool authentication and
through sealing; complete authored source/import populations, selected emitted
fragments, tool/sysroot identities, stage, scope, exact argv/cwd/target/budget,
complete actual environment, actual child exits and independent assertion/cover
inventories. Audit reconstructs these independently. The physical Cargo guard
allows only canonical Cargo.toml/lock/src/lib.rs, rejects extra discoverable
sources/build/config/toolchain inputs and symlink parents before/after stages,
walks the physical SDK crate tree against its tracked authored set, and captures
the full registry dependency closure. Effective ancestor and private Cargo-home
config paths have explicit canonical-absence inventories.

[Admission tests](../../../tests/verification/test_generated_owners.py) use synthetic records,
never proof evidence. They reject omitted/unreachable/duplicated obligations,
a misplaced or extra negative failure, changed authenticated source identity,
resealed scope/environment/argv/cwd/budget/build-target/actual-exit drift,
unlisted resealed source inputs and symlink/config inputs.
The synthetic native tests use a private minimal SDK population, including
unlisted-file and symlink rejection, so developer build/cache files cannot affect
their outcome. Actual proof/native admission still checks the complete real SDK.

The initial `522ce3d8` pilot had a local item-selection error: selecting a tuple
`Disposal` declaration with a brace-only selector also swallowed its Drop impl,
then selected that impl again. Compiler exit one is retained as an unqualified
selection diagnostic (`generated-owners-loan-291b503d`, seal
`404d657c33d296a3d679ebde2800b2fcabffb9a7e4299712eb596fefedd561a3`).
Selecting the exact tuple declaration fixed it without product changes. Later
Plain/native/emitted pilots are historical feasibility artifacts; final review
must consume a fresh coherent frozen cohort, not relabel those source identities.

No proof here establishes arbitrary arity, generic/associated-type derive
coverage, arbitrary nested ownership, all panic boundaries, backend policy
compatibility, whole-Store frame completion, provider publication, or IC
rollback. The native nested witness complements the finite formal theorem;
it does not turn it into an unbounded recursive result.

## Reviewed qualification

Root independently readmitted all ten original artifacts from clean producer
`d7c812a14fd0bed15aaf91c92cbc663c4d53f95e`, unchanged SDK pin above, before
this notes-only closure. The original `generated-owners-final-map.json` SHA-256
is `db16fe25b22f8fb5c367c0ec1c6f32496e120aaf9b5a1f8a621d5b110f6183af`.
Producer login mode was true; the complete `all` invocation exited zero.
All five positive formal children exited zero: 49 required assertions and five
covers passed. The raw-Drop negative exited one with exactly its designated
assertion failing, twelve other required assertions passing and its cover
reachable. Three exact canonical source controls were refused. All six native
test children exited zero. Twenty admission tests and docs/index checks passed.
Independent peer review checked observer purity and reversed all Pair/Empty
observations to authenticated emitted bytes. These populations retain the
separate finite scopes and unsafe/lower contracts described above.

Every output suffix below has prefix `generated-owners-` under the original
producer's ignored verification/tmp directory. Seals belong to those original
outputs and are not regenerated by this documentation commit.

| Component | Original suffix | Completion SHA-256 |
| --- | --- | --- |
| Native six | `native-850303ad` | `d66c82935ec9df3f7a19ebe3b13e7ef59c2c9e02056232ad1b532a6375fe79df` |
| Pending-body control | `pending-body-1566b811` | `689d8653cea30d56ed872a2f524db19429787ef06b72de2bf0808a20776d824e` |
| Observation-source control | `erasure-ca997cab` | `9bcd5dac423f811347ac4c430e1745311aa22bafb6cda49af76c14da71c78daf` |
| Emitted-body control | `emitted-body-f6419ece` | `92561b7806ba0782dc4d33cb70502630774ff19184b10bf30cc507778f512d26` |
| Plain loan | `loan-f9a7cc5a` | `f73fa9f54da797d4f4d02e54838034f3012c76c44d649c09d8eff09f1a69cf4d` |
| Uninstrumented Pair | `emitted-original-3fb74d93` | `92b390dc099172da9f92322241dcb7794b50d4e21f7a76ed01140f5cd7ab2a1c` |
| Observed Pair | `emitted-2900c7e7` | `7496d2fc0b2343984767f3d1386b37db0e327dc9979c56c2500b7eb09a333f9b` |
| Partial field retirement | `partial-a02c224e` | `4acbcb4f7b2e524a8a05d21a254fd5decc92ce4a476473baa98b8809a2e70763` |
| Empty brand | `empty-d4a889e8` | `6c52215ddf69e26a257618fca8674b31b8723c0a8dd095389977fc9da10562fe` |
| Raw-Drop negative | `raw-negative-b274ec82` | `6e10f1333c8811f90686469d1244df361fa75ef4f8739052d0b2951dbb02cdaa` |

Two later pilot refusals remain historical diagnostics, excluded from this map.
At `c5a33d3d316260e4508377c5b181c35b26b4f33c`, native six passed but a local
audit mistakenly expected Cargo's ordinary debug/deps path rather than the fixed
content-fingerprint debug/build/package/fingerprint/out path. Its wrapper exited
one before any formal child; the preserved diagnostic JSON SHA-256 is
`cf6e14ca2e30ba55baa9357c0cba50e1b4c2da5d4623c57e441a0c1ec105321c`.
At `16d44a509b3b5d6976a1bb073b5ac35696810187`, the negative's deliberate false
assertion preceded cleanup and pruned later required obligations. Admission
correctly refused unreachable cleanup; its wrapper and formal child exited one.
The preserved diagnostic JSON SHA-256 is
`0eeef04fdd79f05c8bbe7dee4d9381790015d24b9205e36682fa28ebe4fe0bd9`.
The final source observes the raw-Drop effect while the owner is live and checks
all cleanup/cover obligations before asserting the false result. Neither pilot
is relabeled as a final result or a runtime defect. No product code changed;
the runtime-fix counter remains two.
