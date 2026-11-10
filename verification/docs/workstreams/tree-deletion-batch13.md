# Packed opening and closing transport — batch 13

Work starts from factory `a2f73e0b`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. This lane targets the
[deletion risk](../../../research/verification/experiments/2026-11-07-after-batch12-risk-priorities/collections-ashroot.md)
and the complete opening/closing transport left open by
[batch 12](tree-publication-batch12.md). Product source is unchanged and the
runtime-fix counter remains **2**. The original qualification and independent
review below apply only to the declared phase scope.

The [runner](../../tools/tree_deletion.py) selects complete original
`open_entry`, `close_entry` and offset/geometry helpers from the pinned SDK
map source. It also binds complete `strengthen_child`, `merge_encoded` and
`collapse_root` for the separate native complement. Exact reconstruction and
whole-file/fragment pins reject changed product bodies. No runtime algorithm
or assertion is replaced to satisfy the verifier.

## Formal contract and bounds

The formal callers execute actual std Vec allocation/resize/copy_within/truncate
and ordinary automatic Drop through Kani's native64 models. Each initial byte
is independently symbolic; the count and leaf header are initialized to the
supplied valid shape. An arbitrary in-bounds row/child/header observation proves
the relation for every such point. No final image is supplied or assumed.

The source capacity expression is included unchanged. Layouts `(K::SIZE,V::SIZE)`
are `(2,3)` and `(3,0)`, both capacity 31/degree 16. This is not an arbitrary
codec-width theorem. Opening uses count 15 at front, middle or end; closing uses
count 16 at front or last and the one-row branch-parent case. The callers prove:

- Exact new length, count, leaf flag and count-header bytes.
- Every old key/value moves to its specified surviving position; the opened
  hole does not represent an added owner until its caller fills it.
- Branch child positions follow the right-child-hole or removed-child rule.
- Header bytes 2–7 and an independently allocated actual Global Box neighbor
  remain unchanged, with natural cleanup and ordinary safety checks enabled.

The standard allocator, Vec/slice/compiler and Kani/CBMC model contracts remain
trusted leaves. These are initialized byte owners, not decoded nested Hylix
owners, Arena blocks or physical provider capabilities. Equal encodings alone
do not establish distinct retained-edge ownership. Full generic-width/position
induction, physical codec interpretation, arbitrary tree ordering/history,
complete `remove_from` and the strengthen/merge/collapse owning join remain open.

The declared inventory precedes execution: seven formal callers contain
46 authored assertions and one required reachable cover. Two closed constant
branches exclude their exact source-known assertions from the corresponding
caller inventory; no report-derived obligation population is used. Global
unwind 1024 accommodates byte movement. The separately sufficient
`memcmp.0:17` bound covers every at-most-16-byte observation and retains its
unwinding assertion. Each harness keeps the normal 90-second cap.

The semantic negative makes the false claim that the old key in slot one stays
there after front opening; only its exact designated assertion may fail. The
separate source control omits the real opening key shift and must fail canonical
source reconstruction even after its local receipt is resealed.

## Native complement and reproduction

The native suite compiles the same exact selected helpers with the pinned
production compiler. Six fixed scenarios include branch-left/leaf rotation,
both merge directions, branch/leaf root collapse and rotation reachability.
They check initialized byte planes, source/header/exterior frames and exact
node-release observations on a supplied four-slot successful decoder/Storage
instance. Each constructor supplies a different deterministic byte pattern.
The image is a native byte fixture, not the real Hylix Arena or an owning codec.
Search and recursive deletion are not executed; unchanged carrier length is a
local collapse-field frame, not proof of complete tree cardinality.

Run on clean committed source with the integration owner's preprovisioned tools:

```sh
python3 verification/tools/tree_deletion.py all
PYTHONPATH=verification/tools python3 -B -m unittest test_tree_deletion
```

The runner owns its lease and private target/cache. It records actual commands,
complete explicit child environments, source-authored inventories and exits;
original receipt/report seals are reconsumed by `audit --output PATH
--seal-sha256 HASH`. No tools are installed and all generated evidence stays
under ignored `verification/tmp` until root review and cleanup.

## Diagnosed composition frontier

Initial producer `614f1c9f7` expanded a proof-only per-byte generator loop; it
was interrupted before a qualified cohort. `71964c98d` replaced that constructor
with a complete symbolic array prefix: rotation reachability passed, but the
full merge caller reached the ordinary 90-second cap. Later point observations,
the sufficient memcmp bound and static assertion messages at `bcd161c18`,
`7325c7276` and `914ff41e3` did not close that full composition; owned remaining
callers were stopped instead of repeatedly consuming the cap. Those pilots are
unqualified and their abandoned formal entry points are superseded in history.

A stop-on-first-failure diagnostic was unsuitable: CBMC first reports Kani's
intentional reachability assertion, and Kani's parser does not accept that raw
stop-on-fail protocol. This supplies no runtime counterexample. Native varied
byte/probe diagnosis passed separately. The phase cut at `c66726b64` then passed
all seven callers in 159.203 seconds, before the final neighbor/admission additions;
that early result is not the final qualification or a complete deletion theorem.

## Reviewed original cohort

Qualified producer `d513d77506546c52c997bccf447f4a3560831946`, SDK at the
unchanged pin above. Root independently reconsumed all four original artifacts,
including exact source/staging/tool/environment/process declarations, complete
source-authored obligations, report checks and native compiler/executable
identities. All four authored file pins were also independently compared with
the current source. This audit did not rerun proofs or native execution.

| Original suite | Outcome | Seal SHA-256 |
| --- | --- | --- |
| `body-control-68d45594` | Resealed omitted opening key shift rejected | `efb435822e94d44e7552d58b3a8d10068468b14f0ef1ff447d01f32ba283f788` |
| `native-959f9a4a` | Pinned compilation and full-helper finite scenarios exit 0 | `a48c3fde10562386bc50d4316927fc55eb25db0d340f673bcd48a3ddd84c21ad` |
| `proof-6caa61ed` | Seven callers: 46 assertions and one reached cover; 3,944 total checks admitted | `081b093d762ab34c10e7d4eaa0111b99c9649d034bab088c4c76ee6e387f61f3` |
| `negative-ec5655ef` | Exactly one designated assertion fails; other checks admitted | `5044bd0f9a53b1fb39a9c3af6b16c6de1492d5cd84499071bd50769731e5bb36` |

Original directories begin `verification/tmp/tree-deletion-20261107T1235`
(positive: `123553`, negative: `123937`) in
`playground/verification-20261107-13/b-deletion/`. Cohort map
`verification/tmp/tree-deletion-20261107T123954Z-cohort-98041cea/map.json` has
SHA-256 `9d3bb6177cc15dca4662f4e0585a173e1dbb26c4488abff5fcbde21251c9211e`.
Positive solver time was 202.445 seconds across seven separate callers; the
negative took 10.970 seconds. These are original-cohort timings, not a full
verification duration or runtime performance measurement. Eight focused
admission tests passed. Full deletion, physical owners and arbitrary layouts/
counts remain open; generated evidence stays ignored and is removed after review.
