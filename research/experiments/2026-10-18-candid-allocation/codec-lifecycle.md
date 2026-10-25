# Compact codec allocation lifecycle qualification

The 32 KiB candidate passed actual wasm64 PocketIC 16 lifecycle checks. The candidate SDK source tested is `1342f5ef`; the fixture and typed client are frozen at `08f16d16`. No SDK source changed during this qualification. [Result](codec-lifecycle-final/result.json), [source and artifact proof](codec-lifecycle-final/qualification.json).

The fixture uses the ordinary generated Candid decoder, two separately installed canisters on different application subnets, and the normal executor and root lifecycle hooks. Its test endpoints remain in `async-probe`, outside application roots. A peer gate is closed before the request and explicitly released after every competing operation. The peer resumes through real IC callbacks. The runner asserts that the original ingress remains pending after each competing call; there is no elapsed-time assumption.

| Gate | Actual assertion |
|---|---|
| Escaped decoded argument | A 4 KiB decoded `Vec` starts in the compact arena and remains byte-correct across `await`. |
| Pressure and fallback | Twelve separately decoded 4 KiB values remain live; four occupy compact storage and eight fall back to general storage. |
| Compact query discard | Before pressure, the query positively checks compact input origin, mutates transient pins and allocates a reply; the next observation has exactly the original committed pins. The exhausted-domain query is also checked. |
| Trap while selection is active | A custom Candid serializer allocates and verifies compact origin, then traps before the codec scope exits. A subsequent ordinary body allocation positively verifies general origin. |
| Heap and root rollback | A late trap corrupts a known compact pin, attaches another decoded value and mutates the root; exact pin checksum/count and root state are restored. |
| Large input fallback | A 64 KiB decoded input has general origin and exact bytes. |
| Reallocation after await | The held compact allocation grows to 64 KiB outside codec scope; original prefix and new tail are correct, and the resulting pointer has general origin. |
| Free and reuse | Pins are freed outside codec scope; a subsequent decoded pin again fits compact storage. |
| Changed-binary KEEP | V1 and V2 hashes differ. Root values survive, transient pins/counters reset, and a fresh decoded async hold and growth succeeds after upgrade. |

The compact range is `[2 MiB, 2 MiB + 32 KiB)`. The held input began at address 2,105,136 and grew to general address 2,173,392; after KEEP the same check grew to 2,132,480. The exact 64 KiB byte checksum was 3,842,048 both times. Numeric address checks are private to this fixture, not application API requirements.

Both Wasms are 1,181,225 bytes; generated interface metadata matches each artifact. The recorded before-build, after-build and after-run inventories contain 385 identical source inputs. Separate input guards cover the executed runner binary, its source, the PocketIC binary, and the artifacts. The actual installed hashes match the receipt. These checks establish ownership and rollback behavior, not a memory-fault count or a performance measurement.

The first attempt used a finite 64-callback delay. Its pending-ingress assertion correctly failed when that delay ended too early; [the rejected attempt is preserved](codec-lifecycle-attempt1/failure.json). The successful run replaces that timing assumption with the explicit release gate; it does not weaken the pending assertion.

Reproduce with the pinned environment: build `async-probe-v1` and `async-probe-v2 --features revision-two` using `ver1/tools/build-app.py`, create the normal source/artifact manifests, then run the existing `ver1/tests/apps` typed PocketIC client with `--codec-only`. The full default application client includes this qualification as well as the existing application and executor suites. Use a short `TMPDIR` under the repository for PocketIC sockets.

The codec arenas never reset at scope or message boundaries. Decoded arguments, replies, type caches and futures retain normal Rust ownership. The fixed partition reduces general contiguous capacity by 32 KiB; when compact storage is full, ordinary fallback remains valid. This gate does not change the Candid wire format, decoding checks, quotas, stored formats or async execution machinery.
