# Raw IC Wire SDK build proof

The shared SDK foundation is `8b4cde2d` plus the service-only constructor fix `81606116`; the fixture is `1ac71002`. The fresh canonical build preserves all 330 frozen inputs and validates actual linker output. Public Candid contains only `arm_timer` and `protocol_version`, with no constructor. Explicit raw metadata covers synchronous/asynchronous update, query and the SDK timer executor; the artifact checker verifies their exact names/modes against the exports.

The fixture's private initializer has Serde traits only. Its raw bytes are bounded before Store initialization, so compilation also proves this path needs no Candid constructor type. SDK timer request/reply use framed IC Wire, preserve self-caller admission, and retain the existing executor/callback/cleanup mechanism. Public Candid endpoints and external management calls remain ordinary Candid.

Focused release validation passed 20 unit checks and five timer documentation examples before the constructor metadata follow-up. Fresh canonical native/Wasm compilation verifies the follow-up, including service-only output and the compiler-emitted raw custom section. The final attempt took 7.137 seconds for the native stage and 2.753 seconds for raw Wasm; these warm-stage values are build receipts, not a speedup claim. Initial fixture/timer-metadata test mistakes are retained in the evidence archive.

There are no actual IC calls or performance results in this packet. User-requested iteration measurement remains the matched RRT/HRRT heavy workload. `evidence/receipt.json` pins canonical outputs, frozen source closure, native logs and the independent source/artifact review; the archive preserves exact artifacts without copying another source checkout.
