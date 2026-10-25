# Old-image admission observation

The exact old c865 Nyxus artifact was populated, drained and successfully KEEP-upgraded to itself. Upgrading it to af832 then rejected at the compiled catalog admission boundary, before the original post-upgrade callback. The old module hash, all four application states, and every available typed history block matched exactly in in-process assertions afterward; ordinary old-code queries continued.

This is a bounded observation from a longer host gate that **failed later**: a subsequent old-code KEEP retry hit `CanisterInstallCodeRateLimited`, so fresh post-rejection heavy work did not run. The original failure remains unchanged. Compared state/history values were not serialized before that later exception; the frozen host script and its completed assertion names are retained. This is not a whole-gate PASS or a byte dump of all linear memory.

The initial textual-trap expectation was incorrect for this route. Fourcans uses `root/admission.rs`, which compares the saved and target catalog digests and returns an integer. Official exact-artifact WABT output shows function3624 calling admission2282, rejecting return≠1 with `unreachable`, then calling original post-upgrade2284 only on acceptance. The attempted-upgrade profile contains admission and the rejection endpoint, with no2284. Official DWARF resolves the actual saved-digest comparison to admission.rs11–13. Both old pre-upgrade and new post-upgrade dispositions are discarded.

The outer trace has no dropped executions/instructions or detail truncation, and the ledger reconciles. Its instruction-profile truncation flag records an omitted origin dictionary. All368 recorded blocks were resolved against the exact archived DWARF/source bundle and static charges sum to the ledger; this does not make that omitted dictionary complete. No pricing claim is drawn from this diagnostic.

The old-control and candidate postguards each checked12,267 recorded files and passed. Main source was released immediately afterward. See `ABI-OBSERVATION.json` for exact receipts and bounds. Earlier host409/hash/text assertion failures are retained separately.
