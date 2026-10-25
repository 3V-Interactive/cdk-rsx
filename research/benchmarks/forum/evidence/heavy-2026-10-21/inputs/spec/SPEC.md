# Harbor Forum — frozen application contract, v1

Build a working single-canister community forum, with authenticated users, moderator-managed categories, topics, replies, likes, watched topics, read positions and paginated views. Focus on a complete maintainable backend, not a browser frontend. All public business methods below must work and enforce the same rules. Do not modify the CDK or compare against another implementation. Keep notes.md recording friction, bugs, omissions and every workaround; continue through minor issues, stop only on actual blockers. Make sensible idiomatic collection/index choices; do not scan all posts to fetch one topic page or user page. No benchmark-specific result caches or fake rows.

The authoritative public API is forum.did. Use your assigned SDK’s normal native public transport. The benchmark client adapts transports while preserving these exact logical methods, argument/result types and business behavior. All IDs, timestamps, counters and cursor values are nat64; lengths and limits are nat32. No floats or platform-width integers in messages. Method names and case-sensitive field/variant names must match exactly. The .did describes the shared logical types; implementations with a native codec must expose those same types and generated interface metadata, without adding a Candid adapter. Do not change SDK sources.

## Identity, ordering and bounds

- Caller principal is the authenticated identity; clients cannot submit another user's ID for mutations. Anonymous users can read but not mutate. Register assigns the next user ID; principal can register once. Usernames are unique ASCII [a-z0-9_] length 3..32. Display name 1..64 UTF-8 bytes, bio 0..256.
- User IDs 1 and 2 are moderators; the installer/controller alone may call seed_batch. A registered moderator creates categories and can hide/unhide another user's post. A normal user may edit only their own visible post. No user deletion in this contract.
- Category name 1..64 bytes; topic title 1..120; post body 1..4096. Text lengths use UTF-8 bytes. Topic creation also creates its first post atomically. A reply is a post in an existing unlocked topic. Only moderators lock/unlock topics. Like and watch setters are idempotent, not toggles.
- Lists have 1..50 items. Topics and user-post lists are ID-descending; `before=0` means start, otherwise exclusive upper ID bound. Topic posts are ID-ascending; `after=0` means start, otherwise exclusive lower ID bound. `next` is Some(last returned ID) exactly when at least one more matching item exists, else None. Cursor is a numeric bound: arbitrary, nonexistent and out-of-range values must be safe and deterministic, with no panic or unbounded scan.
- Hidden posts remain in pagination and counts, but render body as empty text. They cannot be edited or liked until unhidden. Count includes hidden posts. A like edge (user,post) exists at most once; count never underflows. Author/counters/indexes and changes to topics/posts must remain consistent.
- Mark-read requires post belongs to topic and advances monotonically to max(previous, post_id). It does not move backward. A watched topic is unread iff topic.latest_post_id exceeds that caller's last read (default 0). Watch state is private to the caller.
- There are no remote calls, timers, external services, async jobs or unbounded cleanup. IC trap rollback supplies atomicity. Business rejections return Error without partial changes. No application-local undo journal.
- User/Topic/Post DTO fields are exact and returned fully (except redacted hidden body); no omitted payload to improve benchmarks. `created` and `updated` are logical sequence numbers: increment global `sequence` by one for every successful state-changing business operation, including registration, category creation, first creation of a like/watch and edit/moderation/read advance. Idempotent setters and rejected calls leave sequence unchanged. Topic `created`/Post `created` use operation sequence; Post.updated initially equals created. Appends update Topic.latest_post_id; topic post_count includes first post.

## Features and endpoint rules

- register(display info), update_profile: profile changes preserve principal/username/id and require registration. Update-profile changing either value consumes one sequence; both unchanged is idempotent.
- create_category: moderator; create_topic and reply: registered, category/topic exists, topic not locked. IDs are assigned monotonically from 1 globally per type, not per parent. Topic author and first-post author are caller. Reply updates user's post_count and topic post_count/latest.
- edit_post: registered visible author, body bound; changed body advances updated. Same body idempotent.
- set_like: registered; target exists and visible. Successful insert/delete consumes one sequence and updates Post.like_count and global like count; no-op returns current state.
- set_watch: registered and topic exists; one edge per user/topic; changed edge consumes one sequence. No fan-out notification inbox required.
- mark_read: registered, existing matching topic/post; advancing consumes one sequence. set_locked/set_hidden: moderators, idempotent; changed flag consumes one sequence. Hidden toggles advance Post.updated.
- get_user/get_post/get_topic/list_topics/list_user_posts are public reads. PostView.liked_by_me is false for anonymous/unregistered caller. `get_topic` returns full Topic plus its paged posts. list_topics returns Topic summaries containing all Topic fields, no post bodies.
- dashboard: registered; return User plus first 20 watched Topic summaries ordered descending topic ID, with last_read and unread. `unread_watched` counts unread only among these returned watched items, not a global scan. This bounds one realistic multi-index read.
- stats: exact logical collection counts and next IDs, plus sequence. No physical-memory metrics in business API; host measures memory. noop: literal successful update with no state changes, used for loading calibration without subtraction.

## Exact deterministic population

Two independent fresh-install fixtures. Install has no business rows, sequence=0, next IDs=1. Controller then calls seed_batch until all records inserted; seeding is admin-only and excluded from operation benchmarks. Every batch must enforce start offset equals the inserted count for its phase, count in 1..500, no overflow, and phases in order Users -> Categories -> Topics -> Posts -> Likes. Return stats after each. Population commits in earlier calls, never inside measured operation calls. Implement the algorithm below literally; do not substitute a smaller payload.

Small: users=100, categories=16, topics=200, posts=2000, likes=6000.
Large: users=10000, categories=64, topics=10000, posts=100000, likes=300000.

Population configuration is passed on each seed request and must match the first accepted config. `posts % topics == 0`, posts/topics=10 for both fixtures, likes/posts=3. Profiles/category/topic/post bodies are deterministic ASCII:

- user ID u=offset+1; principal bytes are little-endian u64(u) followed by byte 1 (9 bytes). username=`user_` + decimal u zero-padded to 8 digits (length 13). display_name=`User `+decimal u. bio is ASCII `b` repeated 128 times. post_count will be computed from all seeded posts. User principal is this byte principal; no self-authentication hash.
- category c: name=`Category `+decimal c, description=`c` repeated 128.
- topic t: category_id=1+((t-1) % categories), author_id=1+((t-1) % users), title=`Topic `+decimal t+` `+`t` repeated 64, created=t, locked=false. post_count starts 0 and latest_post_id=0 until posts phase. During seed, topics are created without their first posts; normal create_topic still creates first post atomically.
- post p: topic_id=1+floor((p-1)/10), author_id=1+((p-1)%users), body=`post:`+decimal p+`:`+`x` repeated 512, created=updated=p, hidden=false, like_count initially 0. Insert post into indexes, update User.post_count, Topic.post_count/latest_post_id.
- like offset i (zero-based): post_id=1+floor(i/3), user_id=1+(((post_id-1)*17+(i%3))%users). Insert exact distinct edges; update Post.like_count.
- seed does not advance sequence; sequence remains 0 after population. Next users/categories/topics/posts IDs equal totals+1. No initial watches or read positions. Stats counts equal config and sum of post.like_count equals likes.

Implement seed_batch using the same insertion path/index consistency logic as feasible, no whole-DB rebuild. Batch insertion strategies are allowed but document them. Every generated row must be persisted in the selected backend (including text bodies and indexes); no procedural reads regenerating fake records. Stable implementation may retain only small root/metadata and bounded per-call buffers in heap, not a full heap mirror/cache of the DB. Heap implementation deliberately has no upgrade persistence; do not add serialization hooks. All persistent implementations must pass a same-code upgrade with exact state preserved; root will test via backend-appropriate IC upgrade options. Report any unsupported upgrade guarantee explicitly.

## Implementation deliverables

All work under your assigned folder. Deliver source, pinned dependency lock, a reproducible build command producing canister.wasm, forum.did, notes.md, and a short README explaining data/index layout and limitations. Use modular app code, private storage, public business services. Produce meaningful local tests for business invariants where practical, and be ready for shared IC conformance tests. Root will run the same client operations, populations, instruction/latency/memory probes for all implementations. Do not run long benchmarks yourself or create nested agents. Don't read another implementation.

## Frozen clarification A (before first builds)

- list_topics(category_id=0,...) is the global descending topic feed; a nonexistent nonzero category returns NotFound. list_user_posts for nonexistent user returns NotFound. Existing empty lists return empty/None. Category.description has 0..256 UTF-8 bytes.
- Anonymous mutation -> Unauthorized; unregistered caller mutation -> Unauthorized; existing caller/username registration -> Conflict. Missing referenced IDs -> NotFound. Bad text/range/config/count=0 -> Invalid; page limit>50 or seed count>500 -> Limit. Out-of-order or wrong-start seed -> Conflict. Non-controller seed -> Unauthorized. Seed cannot run once completed or after ordinary business mutations; -> Conflict.
- Config must be positive, users>=3, posts=topics*10, likes=posts*3, overflow checked. Normal mutations while seed is partially in progress return NotReady. Once population is complete normal operations work. Fresh install can also be used normally without seed; starting seed is then forbidden.
- Seed phase totals derive from the accepted first configuration. A phase must finish before the next begins. All phases go exactly Users/Categories/Topics/Posts/Likes; a zero-count batch never advances phase.
- Moderators may lock/unlock topics and hide/unhide posts; editing still requires author. Hiding retains likes/edges and is not deletion. PostView.liked_by_me reflects existing edge even when hidden, with body redacted.
- A successful create_topic consumes ONE sequence for Topic plus first Post, and assigns one topic ID plus one global post ID. Reply consumes one. Same body/profile/flags and all idempotent setters leave sequence unchanged. seed never increments sequence.
