# Round 3 fixes and qualification

The working baseline was unified commit
`596b948f650616eb6d84cb03a4ed9ec4d0be8386`, SDK tree
`5806afa790fd483c89e95bfda4b924c821860b27`. The frozen reference archive
matched 2,003 Git blobs. Installed checks used PocketIC 16.1.0, SHA-256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
[Round 3 results](../overview.md)

| Finding | What we changed and verified |
| --- | --- |
| Rechain timers | The ignored DAO follow-up at `playground/xx2-round4/` uses the maintained Reactor IC controller and its shared scheduler. It passed populated KEEP, signed tip verification, and deferred publication. [DAO](dao-reactor.md) |
| Wire request caps | The maintained root-authoring fixture accepts a 132-byte frame containing the widest key and 120 UTF-8 bytes. A 124-byte frame with an overlong field returns a typed business refusal. A well-formed 133-byte frame traps before argument copy. Both refusals preserve the score and last key. The fixture keeps the SDK's default allocation, node and depth allowances. [Root authoring fixture](../../../../../tests/canisters/root-authoring-probe/README.md) |
| Wasm predecessor restore | The maintained Ashroot fixture used the trait-qualified predecessor contract in actual wasm64. A populated Hylix reindex passed, including the frozen generated client and fresh indexed writes. A late restore trap restored the V1 module, rows and stable bytes. [Wasm restore](wasm-restore.md) |
| Build roots | A fixed-root rebuild was byte-identical. The existing qualification tool passed a cross-root pair with an exact compiler alias in quarantine, with forward/reverse KEEP and the existing rejection and rollback controls. [Build roots](build-roots.md) |
| Certificate byte representation | Three existing fields now use the Wire bytes adapter. Both generated clients verified the same live signed replies against each installed server. Native tests checked identical reply bytes and the node-budget difference. [Certificate fields](certificate-bytes.md) |

The Wire case extended the existing five-image root-authoring setup. All six
installed lifecycle groups passed, and each image's receipt verified 1,857
input and output files. V1 prepared Wasm SHA-256 was
`652d9b39149f75b2a3dd83295d33d6152cdaecf47dd0eef4ee0eb83f156d56dd`.
The source closure manifest SHA-256 was
`117dc83f59ad93383dad3ff1b37526846ab960e28fdd2bcdc54509b8834c4e33`.
[PocketIC driver](../../../../../tests/pocketic/root-authoring-lifecycle.mjs)
