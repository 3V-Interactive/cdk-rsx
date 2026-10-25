# Harbor Forum — heavy operations extension, round 2

This extends SPEC.md/forum.did by exactly three methods; existing behavior and fixtures stay unchanged. Build in your assigned app only, using its assigned SDK and normal transport. Do not read other implementations or change SDK code. Original ordinary-operation source/artifacts are preserved in ../round1-snapshot/. Native tests, updated exact interface, build receipt, notes and working canister.wasm are required. Do not run long benchmarks; the shared host will do that. Continue through minor friction and document all workarounds. Stop only on blockers.

All three methods require a registered moderator (user 1 or 2). Otherwise Unauthorized. Partially seeded databases return NotReady to authorized moderators. limit=0 -> Invalid; above each maximum -> Limit. after is an arbitrary exclusive lower ID bound, including nonexistent/max-u64 values: no overflowing after+1 arithmetic. Scan ascending IDs. next is Some(last returned ID) iff another matching source record exists, else None. Empty results leave sequence unchanged. Derived summaries are initially empty; do not generate summaries during population or cache/skip maintenance results. No rows or text may be generated procedurally on reads.

Every nonempty successful maintenance UPDATE consumes exactly one global sequence, regardless of whether existing summaries already match. Query audit never changes state. Summaries are derived snapshots refreshed only by maintenance; ordinary mutations do not automatically refresh them. Store actual complete rows using the assigned backend. Existing logical stats counts exclude these two derived-summary maps.

## Exact shared computations

Word counting runs on the actual UTF-8 body bytes: a word starts when a byte outside ASCII whitespace (0x09..0x0D or 0x20) follows whitespace/start. Hidden bodies remain stored and are inspected by these authorized maintenance methods; all counts include hidden bodies, except visible_posts.

Use wrapping 64-bit FNV-1a: initial h=14695981039346656037; for each byte b, h=(h XOR b)*1099511628211 modulo 2^64. mix_u64 feeds exactly 8 little-endian bytes. mix_text feeds mix_u64(UTF-8 byte length), then every byte. Do not use the language/platform's default hash.

post_mix(h,p) feeds, in order, mix_u64(p.id), topic_id, author_id, like_count, hidden as 0/1, then mix_text(p.body). It reads the complete stored body. Counter arithmetic cannot overflow for valid fixture and message limits; hash arithmetic intentionally wraps.

When folding PREVIOUS summaries below, start at the FNV offset, skip absent rows entirely, and for each existing row feed every numeric field in its exact declaration order in forum.did (including its checksum). The count is the number of existing rows, not number changed. This makes persisted maintenance state observable without adding extra actor methods.

## 1. audit_content(after_post, limit) — query, max 4096 posts

Visit at most limit real posts with ID > after_post. For every post fetch its actual Topic and User, inspect the complete stored body, count bytes/words/likes, collect distinct author IDs and group totals by actual topic.category_id. Do not infer joins from seed arithmetic. checksum starts at FNV offset; for each post run post_mix, then feed topic.category_id, topic.locked as 0/1, user.post_count, mix_text(user.username), mix_text(topic.title), in that order. Categories return ascending category_id, each with posts, visible_posts, body_bytes, words and likes. through_post is last visited ID, or after_post if empty. scanned_posts and totals describe exactly the visited rows. distinct_authors counts visited author IDs. next follows the common rule. This operation performs genuine text processing, joins, aggregation and temporary memory work, with a compact result.

## 2. reconcile_topics(after_topic, limit) — update, max 128 topics

Visit up to limit real Topics ascending. For each, traverse every associated real post in ascending post ID using the topic index, count full-body bytes/words, visible posts and sum stored like_count. Compute posts and latest_post_id from actual rows (0 for empty). checksum starts at FNV offset, feeds topic_id then post_mix for each post. Do not trust seed formula or the old topic counters.

Before writing, fold any existing TopicSummary for each selected topic into previous_checksum and count previous_rows. Refresh Topic.post_count/latest_post_id from the scan and insert/replace the complete TopicSummary even if equal. The result rows are ascending TopicSummary records, scanned_posts is their summed posts, next is based on Topics. Summary writes and sequence must persist atomically with the operation. This is real multi-row scan-and-write maintenance, not a read-only dry run.

## 3. rollup_authors(after_user, limit) — update, max 256 users

Visit up to limit real Users ascending. For each, traverse every actual authored post ascending using the author index; count posts, visible_posts, full-body bytes/words and likes_received from stored like_count. checksum starts at FNV offset, feeds user_id then post_mix for each authored post. Then visit ALL of that user's real watch edges in ascending topic ID, fetch Topic and last-read (default 0), count watches and unread_watched (latest_post_id > last_read), and feed topic_id, last_read, latest_post_id into checksum. Do not restrict this maintenance scan to dashboard's 20-item presentation bound.

Before writes, fold existing AuthorSummary rows in user order into previous_checksum and count previous_rows. Insert/replace each complete AuthorSummary even if equal. Return rows ascending user_id, scanned_posts as sum of posts, and next based on Users. This performs multi-index reads, full text processing and hundreds of durable summary writes. Normal User.post_count stays unchanged; this is a reporting snapshot, not a new business authority.

## Correctness and measurement requirements

Use indexes instead of unrelated global scans; shared loops/helpers are fine. Builders may make normal idiomatic representation choices, but do not add benchmark-only shortcut caches, precomputed source checksums or seed-specific algorithms. Root composition stays declarative. No new background workers, timers, remote calls or journals.

Tests should cover: unauthorized/bounds/max cursor; exact hand-calculated small text/hidden-body joins; ascending order/cursors; first summary previous_rows=0 then repeated summary previous_rows=count; a real body/like/watch/read change affects refreshed derived state; summaries persist over the assigned persistent backend's normal reopening/upgrade. The heap arm deliberately loses all state on executable replacement. Existing tests and API behavior must continue to pass. No cross-version migration is requested: fresh prototype schemas may change in place.

The host will seed the unchanged Small and Large fixtures before measurement, add ordinary watch/read activity outside measured calls, and measure multiple distant windows for each heavy method. It will compare exact returned aggregates/checksums, maintained state and sequence across implementations, complete execution instructions, page charges, memory growth and local wall latency. Query/update budgets remain normal IC budgets: if a range is too large it is a measurement/calibration finding, not permission to raise runtime limits or drop work.
