# Historical Candid phase probes

This is a benchmark-only tool for the four exact archived wasm32 app artifacts named in `../phase-plan-probes.json`. It does not rebuild or modify the current SDK. Its input hash, function names, function indices, operator ordinals and called function names must all match that reviewed plan.

```sh
source /srv/shared/code/icrustmem/ver1/tools/env.sh
CARGO_TARGET_DIR=/srv/shared/code/icrustmem/bench/target cargo build \
  --manifest-path /srv/shared/code/icrustmem/tmp/2026-10-18-candid-cost/instrument/Cargo.toml \
  --target x86_64-unknown-linux-gnu --locked
# Use absolute paths matching the plan. Output must not already exist.
/srv/shared/code/icrustmem/bench/target/x86_64-unknown-linux-gnu/debug/candid-cost-instrument \
  ORIGINAL.wasm ../phase-plan-probes.json OUTPUT.wasm
```

The transformer appends functions and globals without shifting original indices. It inserts `() -> ()` calls at reviewed boundaries, preserving the live operand stack and copying every original instruction byte verbatim. Removing the inserted calls must reproduce every original body. It also proves unchanged imports, data, memory, table, start, element and custom sections, then validates the complete output Wasm. Original bodies are intentionally **not** byte-identical once probes have been inserted.

Only the three original generated `transfer`, `checkout` and `preview` exports activate probes. Each successful method must execute one start and one stop for each of four phases. The exported query `candid_cost_totals` returns fifteen top-level Nat64 values: `(whole_sum, whole_count, whole_last, input_sum, input_count, input_last, decode_sum, decode_count, decode_last, encode_sum, encode_count, encode_last, reply_sum, reply_count, reply_last)`. Query writes and growth occur on one temporary page and are discarded by the IC. Measurement probes only change appended globals.

- Input: allocation and copying of the argument buffer by the original SDK helper; subsequent buffer destruction excluded.
- Decode: Candid deserializer construction through its successful destruction. Caller configuration and setup, input copying and input-buffer destruction excluded.
- Encode: Candid serializer construction through its successful destruction. Reply transport and final output-buffer destruction excluded.
- Reply: first reply-append call through `msg_reply`, excluding final output-buffer destruction.
- Whole: metered generated endpoint through return, including probes and observer setup. Later validation/bookkeeping is excluded except any prepaid basic-block tail. Scheduler-only round overhead is outside this canister counter.

The intervals include allocation and memory-tracking charges incurred during those phases; they do not measure a context-independent Candid CPU price. Instrumentation can move small charges across basic-block boundaries. Report the new whole total alongside the unchanged historical whole-only observer, and use the newly observed whole total as the percentage denominator. Never attribute the remainder entirely to business logic: it also includes runtime, setup and buffer cleanup.

Two native tests cover a live operand stack across an inserted call, original-byte preservation, and rejection of a wrong artifact or callee. Runtime qualification compares plain original, historical whole-observer and phase-observer variants against the same independently populated state and 32 distinct inputs, with no query inside a measured sequence.
