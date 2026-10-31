# Sequential workspace reuse review

The fixture-only patch is accepted at the source/privacy boundary. It moves
`AliceWorkspace` and `BobWorkspace` from each `Query` into one `Fixture`.
All uses borrow their respective typed scratch exclusively and synchronously;
the fixture keeps one static `Program` for its entire lifetime. Probe cases
allocate scratch per case and do not rebind it across programs.

The algorithm runtime is unchanged. Garbling clears Alice scratch before use,
copies the current output map and Bob input pairs into that query's private
owner, and clears scratch before returning. Evaluation clears Bob scratch
before use, copies its single active output into the current query, and clears
scratch before returning. Thus no label, delta or map from one query remains
in reusable scratch for another. Query-specific random material, input labels,
Bob labels, requests/replies, output maps and query identities remain separately
owned and fresh within each cohort. No await, concurrent call, cross-party
scratch alias, new cache or secret-dependent schedule is introduced.

Every gate, per-call wipe, output check, decoded answer and checksum still runs.
The mutation reduces workspace allocation multiplicity. Reusing their physical
pages within one message can reduce first-access/dirty charges; those actual
page charges must be retained in both body and whole-update results. This is a
fixture composition improvement, not a change to the primitive equations or a
claim that earlier-message staging removes page fees. The unchanged admission
bound remains conservative.

Only `crypto/bench/private-los/canister/src/fixture.rs` changes among the native
source receipts:

- Before: `dbf9e4d25b88f61748c3128cc3e962e475a0286b2055cbad91fc18f798a13cab`
- After: `3813fa3330fda11387a97b68fbbe90a22be828b4d28f1c765c3d0601975b35da`

The original native executable is retained compressed; its uncompressed hash
matches the original receipt
`55a71b32f9c3b51b752d71a29e6f85aa6aa0df3ba5a708f6c30177602c8b9ef3`.
The new executable hash is distinct. Both full native reference JSON files are
byte-identical, SHA-256
`2f418e6d5c3a94a4ff7cfb2b33d3f481174849e657bbc5ebe2bbb5122267da9e`.

[`reuse-native-audit.json`](reuse-native-audit.json) records a fresh immutable
artifact/source audit and independent reconstruction of all 48 request/reply
records, 943,360 bytes, using Python integer Half-Gates garbling/evaluation,
OpenSSL AES and Noble BLAKE3. It also rechecks every frozen compiled map against
ordinary closed-segment geometry for all 262,144 position pairs.

The original [`actual-audit.json`](actual-audit.json) and its script are frozen
as the baseline. [`audit_reuse.py`](audit_reuse.py) audits the distinct
`reuse-001` artifacts and results and asserts the exact one-file source change,
identical compiled-program bytes and SDK source closure, and matching per-query
frames, counts and outputs. Its completed
[`reuse-actual-audit.json`](reuse-actual-audit.json) is **PASS**, SHA-256
`f1cc99e6265490a7f06ab7d8644a9fb66dab080c9c6912c422e13b3546e699fe`.

The fresh audit reconciles all 770 primary and 48 structural traces, all 90
matched populations and their 180 measured rows, and the 36 blocked protocol
rows. Native/target byte vectors, compiled gate/hash counts, per-query inputs,
outputs and frame sizes remain identical. Both canonical source archives
confirm that only the fixture source changed, and the compiled programs and
SDK source closure remain identical. The original audit remains byte-for-byte
frozen at `6377fef2...`; the preserved original native executable also verifies.

For actual LOS64 N100, garbling's whole update changes from 4,104,340,997 to
4,025,140,407 instructions. Its page charges fall by 79,200,000 of the total
79,200,590 instruction reduction. Evaluation's whole update changes from
3,492,304,864 to 3,460,624,274, with page charges falling by 31,680,000.
Committed capacity for those rows changes from 61,472,768 to 29,032,448 bytes.
These are measured scratch/page-layout effects with the same gate work and
per-call wiping. They do not qualify a new primitive kernel. The only sample
variance is the retained 45 whole instructions from the same two-to-three-byte
fixture-ID varint transition; body, prelude, postcheck and page costs match.

The final audit additionally checks all six standalone OT reference cells:
chosen 8/80/800/8000 plus base128 and no-op. Exact module/runtime/import,
parameter, output and fuel receipts pass. Those Wasm32-WASI fuel units remain
separate from IC instructions; IC OT and full protocol remain blocked.

The final selected documentation must describe one sequential workspace per
party per fixture. The original frozen benchmark README describes the original
per-query workspace layout and remains evidence of that baseline.
