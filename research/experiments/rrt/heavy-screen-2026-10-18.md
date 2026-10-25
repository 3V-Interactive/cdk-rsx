# Short exact-work heavy screen, 2026-10-18

The three-arrival-round screen runs the existing heavy graph on eight canisters
and drains all admitted work. It changes only the separately named offered-work
window from 30 rounds to 3. Every other workload, topology, batching, budget,
callback, deadline and drain condition remains the same. It reuses a qualified
whole-entry observer artifact; it does not compile one.

From the repository root:

```sh
python3 rrt/bench/fourcans-rsx/scripts/heavy-screen.py \
  --build-dir /absolute/path/to/observed-fourcans \
  --results-dir /absolute/path/to/new-screen-results
```

The wrapper invokes the original diagnostic runner and checks exactly 1,800
roots, 120 children, 1,920 completed workflows, 59,400 visits, 18,000 logical
deliveries, 2,760 blocks and 36,000 wire frames. It checks empty workflow/event
waits, transport, physical calls and callback permits, no traps or failures, and
complete peer/continuation/timer callback tails. The original runner preserves
its canonical-block and certificate checks and embeds its source in the result.
The wrapper writes a hash-linked `screen-receipt.json` beside the raw result.

| Source/artifact | Short instructions | Short rounds | Short batches | Host execution | Full instructions | Full ordinary rounds |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Current-main59 prepared priority | 142,163,808,733 | 27 | 583 | 17.15 s | 1,530,140,048,331 | 325 |
| Phase two | 133,243,800,296 | 25 | 584 | 18.38 s | 1,446,966,902,918 | 307 |
| Phase three | 128,791,306,459 | 22 | 557 | 17.04 s | 1,413,640,522,887 | 296 |
| Earlier original native | 142,060,933,919 | 26 | 521 | 18.34 s | Unmeasured | 305 |

The current-main, phase-two and phase-three ranking agrees with the full
heavy-eight runs for both total instructions and ordinary drain rounds. Short
execution takes about 17–18 host seconds, versus 238–240 host seconds for the
latest full eight-cell runs. These are recorded execution intervals on a shared
host, not an isolated host-speed comparison; compilation and PIC setup are
separate. The script also records total process wall time for new runs. No
compilation was performed for this calibration.

This one calibration supports using the screen to reject expensive candidates
before running final gates. It does not predict effect size or behavior under a
larger retained population. The earlier-original to phase-two throughput order
reverses at full scale (26 to 25 short rounds, 305 to 307 full rounds), so small
scheduling changes cannot be accepted from this screen. Complete final heavy,
populated Chat, recovery/upgrade and broad SDK gates remain necessary.

Baseline identities were verified against source bytes. All 253 captured Rust
files in the prepared-priority control match `59e3bfa1`; its canonical Wasm is
`123d76be86626358da4447d15b8b2afbec0677f915b413857ec4da6bacae594d`.
The earlier original artifact differs only in Takt `engine.rs` and lacks the
prepared-call-priority correction. The original Chat artifact is also earlier
and has 18 Rust-path differences from main59; it must not be described as a
matched current-main Chat control.

[Raw results, exact-count receipts, source identity audit and hashes](heavy-screen-results-2026-10-18/comparison-receipt.json).
