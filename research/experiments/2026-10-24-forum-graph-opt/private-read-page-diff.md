# Private-thread +80k page-set investigation

**The recurring Small regression adds native region 21 within the declared
static reservation.** It is not an extra observed stack, control, bootstrap or
higher-address page. This is an actual included 80,000-instruction charge.

Compared the exact ordinary `private-thread-20-max-bodies` traces for baseline
`f0c3ba4f`, AND `8b9c7185`, Combined `898efeae`, H1 `ef46ab6f` and Dense
`db89b10a`: 16 calls each, 64 matched candidate/baseline pairs. Every pair has
the same query function and sequence, exact structured reply, stable-coverage
page set and a whole-instruction delta exactly equal to the observed heap-fee
delta. No detailed instruction profile, source PC, byte mask or allocator cause
is available from these ordinary traces.

| Candidate | Added heap regions, every sample | Missing regions | Whole/heap-fee delta per call |
| --- | --- | --- | ---: |
| AND | 21 | none | +80,000 |
| Combined | 21 | none | +80,000 |
| H1 | 21 | none | +80,000 |
| Dense | 21 | 20 | 0 |

All observed regions at or above 32, plus region 16, match baseline exactly
sample by sample. No other heap page enters or leaves any pair. Query dirty
tracking is disabled; this is an access-page difference. The raw range lengths
reproduce every included heap fee at 80,000 per 64 KiB region.

Classification uses only each exact artifact's hash-verified `.memory.json`:

- Region **20**: `[1,310,720, 1,376,256)` / `[0x140000,0x150000)`.
- Region **21**: `[1,376,256, 1,441,792)` / `[0x150000,0x160000)`.
- Both lie wholly inside every artifact's static reservation
  `[1,085,440,2,097,152)`. They do not overlap the stack `[0,1,081,344)`,
  hot control `[1,081,344,1,085,440)`, control-base marker 2,097,152 or bootstrap
  page `[16,777,216,16,842,752)`.

The declared `data_end` already extends into region 21 in **all five artifacts**:
1,386,777 baseline; 1,386,857 AND; 1,386,969 Combined; 1,386,985 H1;
1,390,873 Dense. Thus this is not a new `data_end` crossing into another 64 KiB
page. Region 21 contains a prefix of the declared data extent and the linker
`heap_base` export, followed by remaining static-reservation space. Page sets
cannot identify which byte within that region was touched. “Heap” in the trace
means Wasm linear memory, including static and stack, rather than solely dynamic
allocations. Unchanged higher-region sets do not prove individual allocations
or addresses are unchanged. No allocator, inliner or particular static symbol
is inferred.

The 16 requests are reconstructed from the identical receipted, hash-verified
host: caller user **99**, `thread_messages(28, after, 20)`, with `after=1..16`.
Raw request bytes/caller are not exported in these ordinary traces. Each exact
reply contains 20 actual 4,096-byte bodies, positions `after+1..after+20`, from
the same 36-message thread. All five full reply arrays match independently;
their common publisher digest is
`4b8d2aea0f6e19b35372cdc7679817849d26c8c2994649cdc3368466a9564a31`.
Config, all 20 receipted host hashes, one-call-per-sample vectors and Wire schema
hashes agree. Artifact Wasm, manifest, memory metadata, trace and receipt hashes
are verified and recorded in `private-read-page-diff.json`, with every page set
and per-reply hash. Bodies are not duplicated into the audit packet.

This resolves the page class of the observed Small delta while retaining its
real complete-call cost. Exact source PCs and the reason the touch set changes
remain unavailable. No Large extrapolation, PIC/build/source edits, DWARF or
cleanup was performed.

[Exact page sets, artifact identities and input hashes](private-read-page-diff.json). Raw traces remain in the recorded local experiment paths.

## Opening instruction in the H3 diagnostic

Two later, matched ordinary/profiled H3 private-thread calls identify the page-21
opening access. Exact canonical DWARF resolves original function 1842/body 41 to
`page_pool.rs:304`, `Pool<WasmBacking>::claim` reading `self.config.max_pages`.
The raw Wasm contains the corresponding `i64.load 32` followed by the count
comparison. See [the exact source record](static21-origin.json) and
[raw disassembly](static21-disassembly.txt).

This identifies the configuration read for those two H3 calls. The original
ordinary traces have no opening PCs, so it does not retroactively supply source
attribution for every variant. Physical stacks in the H3 captures are partial;
the retained module origin dictionary and page event identify this instruction.

The Wasm factory supplies a constant `POOL_CONFIG`; a separate experiment will
try exposing that geometry to the compiler. Bounds and ownership checks remain.
Any benefit, code-size effect and shared-runtime regression still require actual
measurement; an inline attribute alone proves no improvement.
