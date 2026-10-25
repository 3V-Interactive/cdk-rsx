# Temporary allocation diagnostic on 8eee1667

This branch is diagnostic only. It is not the benchmark candidate and must not be
integrated as a production allocator option. The ordinary 8eee artifacts remain
the authority for instructions and page sets.

Build only retained app with `--features retained,cdk-rsx/allocation-trace`. Use
ordinary `prepare --candid`, without `--page-profile` or `profile-pages`:
the trace-only feature reserves the existing allocator-excluded scratch without
emitting page-profile markers. Full
SDK and standalone app locked/offline metadata resolve. `check-candid` keeps its
normal checks: the two added exports declare explicit `cdk-rsx:raw-methods`
metadata and are absent from public Candid.

After restoring the populated state, send raw updates with empty argument bytes:

1. `allocator_trace_start` (empty raw reply; no decoder/encoder/allocation).
2. The unchanged ordinary `preview` call, with its normal Candid bytes.
3. `allocator_trace_stop` (empty raw reply; disables recording before printing).
4. Fetch canister logs as controller.

Start/stop use direct IC imports and no runtime allocations. Thus the trace covers
the entire intervening call, including argument decoding, body, reply and frees.
Records are written lazily into at most 1024 64-byte entries in excluded scratch.
The recorder never reserves metadata rows, moves payload, clears an entire bank,
or formats with a heap-backed string. Its own CPU/dirty scratch costs are
diagnostic overhead and must not be reported as ordinary candidate costs.

Logs use unsigned hexadecimal words, without `0x`:

```
ALLOCTRACE_BEGIN version count overflow words_per_event
ALLOCTRACE_EVENT index op size align user_offset row_offset extent_start extent_len state
ALLOCTRACE_END count overflow matched printed unprinted_matches
```

`op` low byte: 1 allocate, 2 free-before-release, 3 realloc-request, 4
realloc-result. Bit 8 records the allocation's codec preference. Size/align are
the allocation/reallocation request; frees store zeros. Offsets are relative to
the runtime base at absolute 2 MiB; failed results use `u64::MAX` and zero row
fields. `state` packs row flags, class, live, bump and free at bit offsets
0/8/16/32/48. Flags low two bits are free/large/slab (0/1/2), bit 2 marks a live
first extent, and bits above 2 encode codec/lower/upper (0/1/2).

Stop emits candidate records whose payload range, physical extent or descriptor
intersects runtime-relative `[65536,131072)` (absolute region 33), plus up to three
preceding events before the first match. It prints at most 20 event lines, below
the canister-log retention bound. Require both overflow and unprinted_matches
zero, and the number of event lines equal to `printed`; otherwise the packet is
incomplete. Extent overlap identifies candidates, not proof that every reserved
byte was touched. Compare returned offsets/requests and the ordinary page trace.

The diagnostic reservation changes the protected high bootstrap/scratch gap,
while leaving the low codec/metadata/general geometry unchanged. Verify actual
outcomes, state and memory independently, and keep this build separate from all
ordinary performance comparisons.

The first diagnostic preflight incorrectly used `prepare --page-profile`, which
instruments opcode tracking into this same scratch and corrupted the recorder.
That packet is invalid and is retained as a preflight failure. Ordinary prepare
also correctly rejects marker-enabled artifacts without instrumentation. The
separate `allocation-trace` feature above resolves the conflict without weakening
the final-artifact validation checks.
