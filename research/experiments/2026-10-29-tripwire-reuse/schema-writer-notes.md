# Immediate schema writer experiment

This independent SDK worktree is `schema-sdk/`, detached at fe0bd48d72c939c81a5babd545b6d72027561d87. Only Tripwire builder/mod.rs and derive emission are changed. API/Source/SharedSlice work in other SDK worktrees is untouched. The first candidate is frozen in schema-word-writer.patch; source hashes are in schema-word-writer-sources.json.

## Measured reason and limits

The parent/reviewer's old Heavy16 detailed start capture identifies a v128.load at original ingress::response body207 from address1131240, loading AdmissionPacket's exact16-byte schema15a91c7eaa98eace289d517b77a71974. It opens an additional read-only metered region. The matched old runs show18,000 additional access events (1,440,000,000 instructions); the source observation motivates this candidate but does not prove its full-application savings. LeaseWake's separate vtable region is not attributed to this schema change.

The first prototype adds Builder::new_static<const LO:u64,const HI:u64>. The derive hashes the same descriptor and emits two little-endian literal words. Two safe eight-byte array stores occur in non-inlined word helpers with a compiler-only SeqCst fence between them. No unsafe code was added. Runtime-schema Builder::new remains meaningful for custom clients, and header bounds/zeroing/spare-buffer behavior are unchanged. The reader/open path still receives SCHEMA as before; this first experiment targets only the measured reply writer.

LLVM can pool or merge constants. The two word helpers and compiler barrier are a code-generation hypothesis, not proof. Inspect both exported probe callers and their reachable word-helper bodies. The static path must show immediate schema values and no load from a schema data allocation; inspect the dynamic path separately. Check that no Wasm atomic-fence instruction is introduced. Preserve disassembly and exact compiler/flags/artifact hashes.

## Tiny probe for the sole build owner

`schema-probe/` is a standalone cdylib/rlib depending only on the isolated Tripwire crate. It exports schema_probe_response_dynamic and schema_probe_response_static. Both build the exact Heavy16 AdmissionPacket descriptor. A seven-byte receipt yields41 total output bytes; that is34 header bytes plus7 payload bytes. A native golden test asserts every prefix/schema/descriptor/payload byte, including the exact measured schema. The dynamic writer intentionally keeps the schema array materialized so its presence in the module alone is not a failure: the static call path must avoid loading it.

Use the pinned compiler/cache environment as the root build owner; no compiler command was run by this lane. Suggested focused native checks are the probe test and SDK packages cdk-rsx-tripwire/cdk-rsx-tripwire-derive. Generate the probe Cargo.lock offline once, then use locked builds. Build the probe release cdylib for wasm64 with the same LLVM target features/LTO settings as the canonical Heavy16 build (thin LTO, one codegen unit), using the existing source-built pinned standard library/cache. Root can use cargo -Zbuild-std=std,panic_abort for the standalone target if that is its existing compiler setup. This raw probe is for code generation only; it is not a deployable qualified SDK canister.

Use official wasm-objdump or llvm-objdump to inspect the exported response functions and the write_schema_word monomorphizations. A native golden pass does not establish removal of a Wasm schema load. Only after the writer probe is accepted should this patch be merged onto the API candidate and tested in the real entry path.

## Separate fallback, not applied

schema-volatile-fallback.patch changes only the word helper to eight explicit volatile byte stores, for16 schema stores total. This is a fallback to apply on top of the first patch only if the safe scalar candidate still pools/merges its constants. Each destination is a valid exclusive initialized u8, so byte alignment is satisfied; volatile u64 stores through a cast are deliberately not used because message buffers may be unaligned. The fallback adds an explicit unsafe block with that proof and requires the same native golden/unaligned tests and compiled-output inspection. Do not leave multiple variants in the SDK implementation.

Three builder tests cover dynamic/static byte equality at an unaligned output address, short-header refusal before modification, and maximum2048-byte zeroed header/spare preservation. Existing macro/native DX tests remain unchanged. This lane ran rustfmt and git diff --check only; all native/target code-generation results remain pending the root build owner.


## Writer code-generation qualification

The root build owner ran the native golden test and wasm64 release probe successfully after correcting both slice conversions to explicit `&mut`. The tested two-file delta is preserved separately as schema-word-writer-qualified.patch; the original uncompiled prototype patch remains unchanged for history. Full SDK crate-test results are owned by the parent and are not inferred from the probe.

The raw Wasm is1,152 bytes, SHA-2567ff0c538fcb1a2e25796ea543cb893c9b891ae4d4ba6439dc73313d54a233c7e. Frozen Wasm, WABT disassembly and all tested source/Cargo hashes are in schema-codegen-evidence/qualification.json.

The dynamic control's response function2 contains `v128.load 0 1085440` at Wasm file offset0x134. Static response function3 calls low-word helper1 at0x16d, then high-word helper0 at0x178. Those helpers each contain only local.get, the literal i64.const, and i64.store (plus end). The words0xceea98aa7e1ca915 and0x7419a7777b519d28 reproduce the exact measured schema bytes in LE order. No read-only schema load or fence opcode is present in this static call path.

The compiler fence introduces no billed Wasm opcode in this artifact. The non-inlined helpers also prevent a local pair-store vector merge; removal of the compiler barrier was not ablated, so retain the currently qualified sequence unless a separate probe checks that source change. The safe scalar candidate suffices; the volatile fallback was not applied.

The static caller uses48 bytes of stack staging and then copies the returned array with stack-relative vector loads. Those loads are not schema-rodata loads, but they are real generated work. This qualification does not claim lower whole-call instructions or a removed page fee. The actual Vec/reply entry path and matched Heavy16 run must qualify the merged SDK candidate. Reader/open behavior remains unchanged.
