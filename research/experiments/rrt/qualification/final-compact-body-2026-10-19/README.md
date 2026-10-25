# Final compact + body qualification

The current result is frozen `623f8d6b`, compared with selected `8b239b71`. This packet contains only new canonical metadata, source guards, raw measurements, lifecycle results, focused tests and independent reviews. It pins unchanged controls and full source snapshots by hash rather than copying them again. Source revision623 and the two fixture-only child revisions are recorded in the receipts. The SDK 96 result is a separate final-compact-body-sdk-2026-10-19 packet.

The report is ../../final-compact-body-qualification-2026-10-19.md. Ordinary metrics determine rounds, cycles and latency; observers determine complete returning-entry instructions. Four8 observer placement differs by one round; Chat has small mean-latency and logical-memory negatives. Tiny 32/304-byte component regressions remain in the linked component packet.

Reactor/Takt fixture sources and host clients are unchanged. `bb88020c` adds the existing candidate compact ABI fixture, and `31cd0987` repairs only the standalone positive fixture lock for selected const-SHA. The failed original lock attempt is retained; no-deps metadata was insufficient. Old ABI controls remain immutable historical evidence, with no compatibility reader in current production.

Every archived file has an exact hash. For gzip files produced here, producer_sha256 identifies the decoded original. Existing .gz producers recorded as external references must not be decompressed when checking their recorded hash. A receipt cannot contain its own digest. All stored files and decoded producers are reverified before commit.
