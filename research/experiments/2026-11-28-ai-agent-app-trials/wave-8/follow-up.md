# Wave 8 packaged upgrade follow-up

The [Wave 8 apps](overview.md) exposed a clock assertion and several release
recipes that were hard to run without a checkout. The follow-up reuses their
verified SDK 0.1.0 stage at `8e8778de9083c956287a334220342d7968064dc8` and
notes the separate controls below. Existing test canisters and host helpers
supply the release examples. Their binaries and build receipts stay in the
run directories.

## Consumer clock and admission replies

The packaged session now returns PocketIC's fractional milliseconds.
The benchmark adapter owns the whole-millisecond check. After 1,300 ticks
of an empty public PocketIC instance, the consumer returned
`1795867200000.0012` and advanced by 1,001 ms. The benchmark adapter still
rejected the same fractional input.

The original purchasing capacity Wasm and generated clients completed
2,048 records through source, archive, and ledger using the updated session
helper. The replay removed the lane's round-up workaround. Source and archive
returned the same 6,968-byte full page and the ledger reached the original
certified tip `30246eebb4bad1b6f48a513f90750b75e809f7f3c046c846237bbb32e98f0da8`.
The session and diagnostic changes are at `27d8f1eec`.
[Original clock reproduction](xx16-purchasing-rechain.md#developer-experience-and-diagnostics)

The archive verification check now explains how to recover from a symlinked
vendor directory. A focused test keeps the same refusal and checks the
instruction to copy the verified source tree physically.
[Archive ownership tests](../../../../tests/tools/test-compatibility.py)

A fresh prototype marketplace exercised the typed admission recipe. Two
requests returned `Busy` at 64 pending purchases with the lot and counters
unchanged. After one execution settled, the same client retried and received
the next execution ID. All 65 purchases produced distinct receipts with 65
prepares, sends, and peer requests. The prepared Wasm SHA-256 was
`c6a7d41f3b3e7e2e1cb4cca605cf3a7bf5b43e010f492128e92c8ade27dd59f3`.
[Takt admission recipe](../../../../cdk-rsx/crates/cdk-rsx-takt/docs/authoring.md#return-typed-admission-refusals)

## Installed release examples

- **Ashroot.** The existing packaged probe carried a populated mixed-engine
  database through V1 → V2 Reindex → V3 Recode. The V2 age index updated
  after a fresh insert. V3 converted car ownership and score indexes and all
  three generated clients read the V2 insert. A removal checked the converted
  `SetNull` relationship and its reverse index. The same-image Ashroot and
  standalone Reactor commands also passed.
  [Ashroot recipe](../../../../tests/canisters/ashroot-probe/README.md#replay-reindex-and-recode)
- **IC Wire.** The maintained Quickstart variants passed their descriptor
  checks and both upgrades. The compatible image preserved the original
  writer and 27-byte full page. The new client exercised opt-in labels and
  conditional writes. The incompatible image rejected an old
  writer that omitted a required tag. The old reader decoded a 32-byte short
  reply, and its 128-byte cap rejected a 235-byte full page. Ordinary
  Quickstart passed and retained 34 scores.
  [Wire rehearsal](../../../../tests/canisters/quickstart/README.md#rehearse-wire-evolution-with-the-original-client)
- **Chat.** Three fresh builds from the packaged fixture exercised the
  documented queued-reply, rollback, and late-reply commands. The old client
  kept execution 0 with a single peer effect and no resend. Failed restore
  preserved the old pause, and manual resume completed the original work.
  The V1 prepared Wasm was `2111aac47a41f0afacbb1d1cb195a13a7aa731425f424b9ab1d0b907e217a8d0`.
  [Chat recipe](../../../../tests/canisters/rrt-chat/README.md#rehearse-keep-with-a-queued-reply)
- **Rechain.** Both bundled archive and history runners passed with the
  original verified [Wave 7 builds](../wave-7/follow-up.md#examples-from-the-tools-bundle)
  and the new session. The reader preserved its checkpoint across KEEP. The
  original client verified the mixed history through the certified tip and
  stopped on an unknown required action for the affected projection.
  [Reader recipe](../../../../tests/canisters/rechain-archive-reader-probe/README.md#run-from-a-release)

## Package-scoped SDK qualification

Two independent package sets supplied 26 locked archives per SDK version.
The candidate used a synthetic metadata-only 0.1.1. The native gates passed
against both source closures. The installed gate populated 256 Minima and
Hylix records and preserved 458,752 stable bytes across forward and reverse
KEEP using 12 provisional aliases. Both clients accepted fresh writes. The
raw, layout, meaning, and late restore controls all worked on fresh installs
and refused KEEP at the expected boundaries. The source remained usable.

All three gates reverified with the qualifier at its recorded path. The
qualification report SHA-256 was
`4f21dfbec19e9f12b0d32d4ba906eb089f7dee793bea78f9a3b31bf25f499980`.
The final tools bundle's host independently passed all eight installed checks
on the exact prepared cohort. The verifier refused the original report when
invoked from the separate tools extraction, as it pins the qualifier and
its helper in the run's input closure. The approval registry stayed empty.
[Qualification recipe](../../../../tests/canisters/engine-composition-probe/README.md#rehearse-a-packaged-sdk-upgrade)

## Release rehearsal

Full staging at `fada422b6aa81a64c22602a999b6f83daf6fafa0` verified all 61
crate archives and 1,785 tools inputs. The staged Quickstart admitted KEEP,
retained 34 scores, and accepted fresh writes. The stage's release-inputs
report SHA-256 was
`5c0f22e2f3ae4791ee24e59ac05eda58f26d51af51cc9bd9808e631672e210f2`.

The host copied from the assembled bundle at
`fada422b6aa81a64c22602a999b6f83daf6fafa0` repeated the Ashroot migrations,
Wire controls, both Chat paths, and both Rechain paths from outside a Git
checkout. The verification used the prepared artifacts above, retaining
their original source and artifact paths. Commit
`54d3ff9285922b84f299f76e7eb477c5110c7598` makes the qualifier host submit
the exact prepared Wasm bytes recorded in its report. The tools export at
that commit contains 1,785 hash-verified files. Its archive SHA-256 is
`1ee9c7a4f06579d5496c0250e638ba1323582a8439079836ec78a8c857d8fd2f`.
