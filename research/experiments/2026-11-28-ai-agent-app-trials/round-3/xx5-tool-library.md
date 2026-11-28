# Tool library round 3

The round-three trial reuses the [round-two lending desk](../round-2/xx5-tool-library.md)
and adds an installed rollback case. The business operation is an exchange of
a checked-out tool for a different tool. The trial uses the frozen SDK at
unified commit `4c57b5943ff45130649d3e46429c7601939cbaa8` and SDK tree
`087b314d4f2d7a8b0a4a1b9f403a340497304803`. The app and local notes are under
ignored `playground/xx5-round3/`.

## Rollback oracle

Two feature-gated, controller-only Wire methods expose the chosen test.
`probe_slot` reads the exact slot index and generation for a tool.
`abort_exchange` runs the normal return of tool 3 and issue of tool 4 with
borrower 90 in one synchronous Store write frame. Successful calls change
both shelf bits and advance slot 0 from generation 1 to 2. The fixture
checks the same collection identity and index, the incremented generation,
and both changed shelf bits.

The desk then replaces the nonempty `BitmapSet`, explicitly calls
`retire` on the old owner, and rebuilds the new shelf from the retained
per-tool lookup. Before retirement, the domain consists of two live payload
blocks with no free block and one authority-marker page. The live payload
count falls from two to one and returns to two. Stable capacity remains
196,608 bytes. Rebuilding the shelf therefore reuses the only freed payload
block. The endpoint traps after `root::with` returns, with a witness string
that includes the completed retirement, reuse, slot generation and ticket
number. A controller guard or earlier root error cannot satisfy that match.
[Maintained Minima benchmark and lifecycle](../../../../benches/minima/README.md) ·
[Trapping after the write frame](../../../../benches/minima/src/lib.rs)

The host captures the full stable image before the exchange and compares it
byte for byte after the trap. It separately checks that tool 3 still has
the same active ticket, borrower, slot index and generation, and that tool 4
remains available. It then completes a normal return and reissue, checks the
actual reused generation and first fresh ticket number, rejects the stale
ticket, upgrades with two loans open, and performs new writes against V2.

## Installed result

Both fresh pinned PocketIC sessions passed. The refused visitor call
returned `controller required`. Each authorized trap included the
completed-work witness:

```text
Minima rollback after shelf 2->1->2, bytes 196608, tool 3->4, ticket 2, slot 0 generation 1->2
```

The complete 196,608-byte image before and after the trap had SHA-256
`65573740b907194e3e14f92c898cbd3f344b65e526f7a9da1e69dbb0088bf5a8`.
The business ticket remained 1, borrower 20, and slot 0 still had generation
1. Tool 4 remained available and had no loan. The ordinary return and
reissue then used slot 0, generation 2 and ticket 2. Replaying ticket 1 was
refused. A populated V2 KEEP preserved both live loans and the complete
stable image at SHA-256
`587b663783f347104449e27ac1310f9fac5ef2cd4e749f15ce5897ac819d11df`.
The original generated V1 bindings returned both tickets on V2, and a
fresh V2 issue took ticket 4 and reused existing slot capacity.

Native checking passed with the lane's preseeded registry and a fresh
target. Both canonical builds emitted matching ordered source remaps and
KEEP passed with `PYTHONHASHSEED` unset. The build durations were 86.0 and
27.0 seconds, and each installed repetition took about 9.5 seconds. Those
are local development checkpoints.

## Smallest working provider pattern

The app root acquires one `StableMemory` and calls `Arena::format` once. The
desk's private Nyxus data saves the Arena Root, the two owning descriptors,
the tool-to-slot lookup and the next business ticket. The desk's transient
`RefCell<Arena<Stable>>` supplies bytes and keeps all loans within synchronous
calls. At KEEP the generated root drops its transient app. Restore admits
the saved Store contract, obtains the Root from the owning module, reopens
it with `Arena::open`, and binds the desk. Ordinary external receipts stay
separate from Minima handles. This case uses the IC trap to undo the message.
[Minima provider and restoration](../../../../cdk-rsx/crates/cdk-rsx-engine-minima/README.md) ·
[Store upgrade rules](../../../../cdk-rsx/crates/cdk-rsx-store/docs/upgrades.md)

The Minima guides explain provider restoration and the benchmark supplies the
trap pattern. A small link between them could lead app authors directly to
a rollback test that witnesses the writes before trapping, compares the
whole physical image, and checks the logical references separately. The
authority-marker page should be included when comparing stable capacity.
A business refusal should be checked before mutation. Once a provider or
invariant failure happens after mutation, the generated trap path supplies
rollback.

## Reproduce and identify the build

The runner uses a private Cargo home seeded from round two, the frozen
SDK's `tools/env.sh`, and a fresh lane artifact directory. The local
dependency seed has the app and full SDK workspace packages. Run from
the harness root with Node 24 and the qualified PocketIC binary at
`tmp/pr-benchmark-server-download/pocket-ic`.

```sh
env -u PYTHONHASHSEED bash playground/xx5-round3/run.sh
```

- Both builds captured 1,603 files with `source-before.json` SHA-256
  `715594fd72aa6795fe3efca1b44285b27662fee1ac4f799c3ea654c97216cfe1`.
  The 24 local SDK packages selected by app metadata plus SDK workspace
  manifest, lock and configuration account for 312 captured files with
  digest `2fb579422c51f576468af55959411184487a9f28f3145c111d56ca6594b0ca2d`.
  The builder's full recorded SDK closure has 1,589 files with digest
  `7cb2b2417075c50a35fec52142d84a25bb3bea28e630095a1018b0fd1fd65ab6`.
  The filtered digests hash one line per captured file in inventory order,
  with SHA-256, two spaces, logical repository-relative path and newline.
  The app lock digest is
  `8584101faaec347dc0e9e4e1211f8f1c56d23fd9a8e4ebbd29445dfef376d9b0`.
- All 1,608 tracked SDK blobs in the frozen snapshot matched the pinned
  Git tree. The compiler was `nightly-2026-10-15` with rustc revision
  `7df81381d027710708209f36b98d11b1c88f8d2e`. Node v24.22.3 loaded the
  generated TypeScript. PocketIC 16.1.0 SHA-256 was
  `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
- Each repetition checked 1,623 source and artifact hashes per release.
  Raw results and artifacts remain in the ignored lane directory
  `tmp/ai-app-trials-round3/xx5/run.ChRgjZ/`.

| Release features | Prepared wasm64 SHA-256 | Generated schema SHA-256 |
| --- | --- | --- |
| `rollback-probe` | `1fea0684887918c5bc5bda8f3b0da68b2a79152fbb17b282b3958f5a130caeb0` | `f5c561c5cc7c506866af5831e9714246256dd380fbe6e2f2d096f3679ab16fed` |
| `rollback-probe,revision-two` | `146c91f06f81b3abe89ffa920df0ef7a98d87e8ac1443156bfa3a5765c9208ca` | `5dc706f53a6483b26ed4a73d586afabbfaf5fc9ed9a2a52a8d4c5d951eb91446` |
