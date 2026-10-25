#!/usr/bin/env python3
"""Reconstruct exact fixture facts independently of the JS model and sketches."""
from collections import Counter
from pathlib import Path
import hashlib
import json
import argparse
import gzip

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('small', type=Path, help='Small results.json or results.json.gz')
parser.add_argument('large', type=Path, help='Large results.json or results.json.gz')
parser.add_argument('--out', type=Path, help='Write a new receipt; default prints to stdout')
args = parser.parse_args()
MASK = (1 << 64) - 1
MULTIPLIER = 0x9e3779b97f4a7c15
INTERACT = {5, 6, 7, 8, 9, 10, 13, 14, 15, 16}
ACTIVITY = {5, 6, 7, 8, 11, 12, 15, 16}

def reconstruct(config, samples):
    users, cats, topics, posts, likes = (int(config[k]) for k in ['users', 'categories', 'topics', 'posts', 'likes'])
    kinds, dimensions, activity = Counter(), Counter(), Counter()
    readers, interactors, cohorts = set(), set(), [set(), set()]
    revisions, event_checksum = [], 0
    total = 0
    latest = {topic: topic * 10 for topic in range(1, topics + 1)}
    original_read, changed_likes, authors = {}, {}, {}
    next_post = posts + 1

    def category(topic): return 1 + (topic - 1) % cats
    def post_author(post): return authors.get(post, 1 + (post - 1) % users)
    def post_topic(post):
        if post <= posts: return 1 + (post - 1) // 10
        return created_topics[post]
    created_topics = {}

    def accepted(kind, actor, cat, post, author, size=0):
        nonlocal total, event_checksum
        total += 1
        kinds[kind] += 1
        dimensions[(cat, kind, author % 16)] += 1
        for value in [total, kind, actor, cat, post, author, size]:
            event_checksum = (((event_checksum << 7) | (event_checksum >> 57)) & MASK) ^ ((value * MULTIPLIER) & MASK)
        if kind in [11, 12]:
            readers.add(actor)
            if cat in [1, 2]: cohorts[cat - 1].add(actor)
        if kind in INTERACT: interactors.add(actor)
        if post and kind in ACTIVITY: activity[post] += 1
        if kind in [5, 6]: revisions.append(size)

    def liked(user, post):
        if (user, post) in changed_likes: return changed_likes[(user, post)]
        return post <= posts and any(user == 1 + ((post - 1) * 17 + i) % users for i in range(3))

    def new_post(user, topic, body):
        nonlocal next_post
        post = next_post; next_post += 1
        authors[post] = user; created_topics[post] = topic; latest[topic] = post
        accepted(5, user, category(topic), post, user, len(body.encode()))

    for user in range(1, users + 1): accepted(1, user, 0, 0, user)
    for cat in range(1, cats + 1): accepted(3, 0, cat, 0, 0)
    for topic in range(1, topics + 1): accepted(4, 1 + (topic - 1) % users, category(topic), 0, 1 + (topic - 1) % users)
    for post in range(1, posts + 1): accepted(5, post_author(post), category(post_topic(post)), post, post_author(post), len(f'post:{post}:'.encode()) + 512)
    for post in range(1, posts + 1):
        for offset in range(3): accepted(7, 1 + ((post - 1) * 17 + offset) % users, category(post_topic(post)), post, post_author(post))
    for user in range(1, 66):
        for offset in range(4):
            topic = 1 + (user * 97 + offset * 173) % topics
            accepted(9, user, category(topic), 0, user)
            post = latest[topic] - (9 if offset % 2 else 0)
            assert (user, topic) not in original_read
            original_read[(user, topic)] = post
            accepted(11, user, category(topic), post, post_author(post))
    for offset in range(128):
        user, post = 1 + offset % users, 1 + offset * 6151 % posts
        accepted(12, user, category(post_topic(post)), post, post_author(post))
    for begin, end, post in [(1, 64, 1), (33, 96, 11)]:
        for user in range(begin, end + 1): accepted(12, user, category(post_topic(post)), post, post_author(post))
    for k in range(samples + 1):
        user, post = 1 + k % users, 1 + k * 37 % posts
        accepted(12, user, category(post_topic(post)), post, post_author(post))
    for k in range(samples + 1): new_post(1 + k % users, 2 + k % (topics - 1), f'Discussion reply {k-1}: ' + 'a useful contribution ' * 32)
    for k in range(samples + 1):
        post = 1 + k * 43 % posts
        body = f'Revision {k-1}: ' + 'alpha βeta\t' * 48 + '\nlast word'
        accepted(6, post_author(post), category(post_topic(post)), post, post_author(post), len(body.encode()))
    for k in range(samples + 1):
        post, user = 1 + k * 97 % posts, 1 + k % users
        while liked(user, post): user = user % users + 1
        changed_likes[(user, post)] = True
        accepted(7, user, category(post_topic(post)), post, post_author(post))
    for k in range(samples + 1):
        user, topic = 1 + k % users, 1 + k * 41 % topics
        post = latest[topic]
        if post > original_read.get((user, topic), 0):
            original_read[(user, topic)] = post
            accepted(11, user, category(topic), post, post_author(post))
    for k in range(samples + 1):
        user, topic = 33 + k % (users - 33), 2 + k * 71 % (topics - 1)
        post = (topic - 1) * 10 + 1
        accepted(12, user, category(topic), post, post_author(post))
        value = not liked(user, post)
        changed_likes[(user, post)] = value
        accepted(7 if value else 8, user, category(topic), post, post_author(post))
        new_post(user, topic, f'Interaction {k-1}: ' + 'following the conversation ' * 24)
    for kind in [17, 18]:
        for _ in range(samples + 1): accepted(kind, 1, 0, 0, 0)
    return dict(total=total, checksum=event_checksum, kinds=kinds, dimensions=dimensions,
                activity=activity, readers=readers, interactors=interactors,
                cohorts=cohorts, revisions=sorted(revisions))

def check_discovery(result):
    config, samples = result['config'], result['samples']
    posts, cats = int(config['posts']), int(config['categories'])
    count = 4096 if posts >= 100_000 else 512
    source = [1 + 3 * i for i in range(count)]
    target = sorted(source[16:] + [2 + 3 * i for i in range(16)])
    edits = {1 + k * 43 % posts: len((f'Revision {k-1}: ' + 'alpha βeta\t' * 48 + '\nlast word').encode()) for k in range(samples + 1)}
    def category(post): return 1 + ((post - 1) // 10) % cats
    def size(post): return edits.get(post, len(f'post:{post}:'.encode()) + 512)
    def fold(digest, value):
        for byte in value.to_bytes(8, 'little'):
            digest = ((digest ^ byte) * 0x100000001b3) & MASK
        return digest
    def fingerprint(selected):
        digest = fold(0xcbf29ce484222325, 1)
        for post in selected:
            for value in [post, category(post), size(post)]: digest = fold(digest, value)
        return digest
    source_fingerprint, target_fingerprint = fingerprint(source), fingerprint(target)
    source_set, target_set = set(source), set(target)
    state = result['discoveryAccuracy']['state']
    assert int(state['bloom_insertions']) == posts + 2 * (samples + 1)
    assert state['sync'] is None and len(state['snapshots']) == 2
    for info, selected, identity, fp in [(state['snapshots'][0], source, 1, source_fingerprint), (state['snapshots'][1], target, samples + 3, target_fingerprint)]:
        assert int(info['id']) == identity and int(info['fingerprint']) == fp
        assert info['contract_version'] == 1 and info['posts'] == count
        assert int(info['first_post']) == selected[0] and int(info['last_post']) == selected[-1]
        assert int(info['body_bytes']) == sum(map(size, selected))
        assert info['membership_ready'] and info['categories_ready'] and info['body_bytes_ready']
        assert info['range_imported'] == (count if identity == 1 else 256)
        assert info['ranges_ready'] is (identity == 1)
    rows = {row['label']: row for row in result['rows']}
    live_posts = posts + 2 * (samples + 1)
    for index, reply in enumerate(rows['post-hint-exact-verification']['replies']):
        post = live_posts + index + 2 if index % 2 else 1 + (index + 1) * 37
        assert reply['exists'] is (0 < post <= live_posts)
        assert reply['exact_lookup'] is reply['may_contain']
    for index, reply in enumerate(rows['archive-membership-and-retrieval']['replies']):
        post = 1 + (index + 1) * 37
        assert int(reply['snapshot']) == 1 and reply['member'] is (post in source_set)
        assert reply['exact_lookup'] is reply['candidate']
        assert reply['category_id'] == ({'some': str(category(post))} if post in source_set else None)
        assert reply['body_bytes'] == ({'some': str(size(post))} if post in source_set else None)
    for index, reply in enumerate(rows['archive-range-rejection']['replies']):
        lower = live_posts + (index + 2) * 256 if index % 2 else 1 + (index + 1) * 19
        upper = lower + (255 if index % 3 else 0)
        selected = [post for post in source if lower <= post <= upper]
        assert int(reply['snapshot']) == 1 and int(reply['lower']) == lower and int(reply['upper']) == upper
        assert reply['posts'] == len(selected) and int(reply['body_bytes']) == sum(map(size, selected))
        assert reply['exact_lookup'] is reply['candidate']
        if selected: assert reply['candidate']
    for index, reply in enumerate(rows['archive-audit-256']['replies']):
        start = (index + 1) * 131 % (count - 255)
        selected = source[start:start + 256]
        checksum = 0xcbf29ce484222325
        for post in selected:
            for value in [post, category(post), size(post)]: checksum = fold(checksum, value)
        assert reply['start'] == start and reply['checked'] == 256
        assert int(reply['snapshot']) == 1 and int(reply['fingerprint']) == source_fingerprint
        assert int(reply['body_bytes']) == sum(map(size, selected)) and int(reply['checksum']) == checksum
        assert reply['filter_probes'] == 512 and reply['exact_lookups'] == 256
    expected_difference = sorted([(post, True) for post in source_set - target_set] + [(post, False) for post in target_set - source_set])
    for reply in rows['archive-rateless-reconciliation']['replies']:
        progress = reply['progress']
        assert progress['state']['tag'] == 'Complete' and progress['expected_differences'] == progress['verified'] == 32
        assert int(progress['source_fingerprint']) == source_fingerprint and int(progress['target_fingerprint']) == target_fingerprint
        assert sorted((int(row['post_id']), row['source_only']) for row in reply['differences']) == expected_difference
    for index, reply in enumerate(rows['archive-refresh-and-bounded-import']['replies']):
        assert int(reply['id']) == index + 4 and int(reply['fingerprint']) == target_fingerprint
        assert reply['posts'] == count and reply['range_imported'] == 256 and not reply['ranges_ready']
    return {'status': 'PASS', 'snapshotRows': count, 'signedDifferences': len(expected_difference),
            'sourceFingerprint': source_fingerprint, 'targetFingerprint': target_fingerprint,
            'lookupSamples': samples, 'rangeSamples': samples, 'auditSamples': samples,
            'completeReconciliations': samples, 'partialRefreshSamples': samples}

reports = []
for label, path in [('small', args.small), ('large', args.large)]:
    saved_bytes = path.read_bytes()
    raw = gzip.decompress(saved_bytes) if saved_bytes.startswith(b'\x1f\x8b') else saved_bytes
    result = json.loads(raw)
    assert result['status'] == 'PASS'
    accuracy = result['accuracy']
    exact = reconstruct(result['config'], result['samples'])
    assert int(accuracy['acceptedEvents']) == exact['total']
    assert int(accuracy['eventChecksum']) == exact['checksum']
    assert {kind: int(n) for kind, n in accuracy['exactKindCounts']} == exact['kinds']
    assert int(accuracy['overview']['readers']['exact']) == len(exact['readers'])
    assert int(accuracy['overview']['interactors']['exact']) == len(exact['interactors'])
    assert int(accuracy['revisions']['revisions']) == len(exact['revisions'])
    assert int(accuracy['revisions']['exactBytes']) == sum(exact['revisions'])
    assert int(accuracy['revisions']['weightedBytes']['exact']) == sum(exact['revisions'])
    for row in accuracy['revisions']['quantiles']:
        q = row['probability']; index = (len(exact['revisions']) - 1) * int(q['numerator']) // int(q['denominator'])
        assert int(row['exact']) == exact['revisions'][index]
    left, right = exact['cohorts']
    for name, value in [('left', len(left)), ('right', len(right)), ('union', len(left | right)), ('intersection', len(left & right))]:
        assert int(accuracy['cohorts'][name]['exact']) == value
    assert accuracy['cohorts']['jaccard']['exact'] == len(left & right) / len(left | right)
    for row in accuracy['dimensions']:
        query = row['query']; count = 0
        for (cat, kind, bucket), n in exact['dimensions'].items():
            if all(query[key] is None or int(query[key]['some']) == value for key, value in [('category_id', cat), ('kind', kind), ('author_bucket', bucket)]): count += n
        assert int(row['exact']) == count
    for row in accuracy['popular']['estimates']:
        count = exact['activity'][int(row['post_id'])]
        assert int(row['exactEvents']) == count
        assert int(row['nomination_lower_bound']) <= count <= int(row['estimated_events'])
    for row in accuracy['checkedPostActivity']: assert int(row['exact']) == exact['activity'][int(row['post_id'])]
    reports.append({'fixture': label, 'status': 'PASS', 'acceptedEvents': exact['total'],
                    'checksum': exact['checksum'], 'observedKinds': sorted(exact['kinds']),
                    'revisionCount': len(exact['revisions']), 'revisionBytes': sum(exact['revisions']),
                    'readers': len(exact['readers']), 'interactors': len(exact['interactors']),
                    'cohorts': [len(left), len(right), len(left | right), len(left & right)],
                    'inputResultsSha256': hashlib.sha256(saved_bytes).hexdigest(), 'rawResultsSha256': hashlib.sha256(raw).hexdigest(), 'wasmSha256': result['artifact']['wasmSha256'], 'discovery': check_discovery(result)})
receipt = {'status': 'PASS', 'method': 'Independent Python reconstruction from closed-form seed identities and the frozen deterministic workload, without importing JS model/analytics or sketch algorithms. Validates all published exact accepted-event/checksum/kind/revision/audience/dimension/popularity/activity oracle facts.', 'fixtures': reports}
encoded = json.dumps(receipt, indent=2) + '\n'
if args.out:
    with args.out.open('x') as output:
        output.write(encoded)
print(encoded, end='')
