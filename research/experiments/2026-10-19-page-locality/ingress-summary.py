#!/usr/bin/env python3
"""Summarize complete single-request ingress entries from archived IC traces."""
import argparse
import gzip
from hashlib import sha256
import json
from math import ceil
from pathlib import Path


def summarize(directory):
    files, rows = [], []
    for path in sorted(directory.glob('*.json.gz')):
        raw = gzip.decompress(path.read_bytes())
        trace = json.loads(raw)
        assert trace['wasm_page_size'] == 65536
        files.append({'name': path.name, 'raw_sha256': sha256(raw).hexdigest()})
        for row in trace['executions']:
            if row['api_type'] != 'update' or row['function'] != 'canister_update start':
                continue
            assert row['outcome'] == 'reply', row
            accessed = sum(end - start for start, end in row['accessed_pages'])
            dirty = sum(end - start for start, end in row['dirty_pages'])
            assert row['page_access_instructions'] == (accessed + dirty) * 80_000
            rows.append({'instructions': row['instructions'],
                         'heap_page_instructions': row['page_access_instructions'],
                         'accessed_regions': accessed, 'dirty_regions': dirty})
    assert rows, 'No start executions found'
    summary = {}
    for field in rows[0]:
        values = sorted(row[field] for row in rows)
        summary[field] = {'total': sum(values), 'mean': sum(values) / len(values),
                          'min': values[0], 'p50': values[ceil(len(values) * .5) - 1],
                          'p95': values[ceil(len(values) * .95) - 1], 'max': values[-1]}
    return {'entries': len(rows), 'files': files, **summary,
            'heap_page_share': summary['heap_page_instructions']['total'] / summary['instructions']['total'],
            'scope': 'All completed start updates; whole-entry instructions include heap page charges. '
                     'Access and write events are distinct charges. Queries and downstream work are excluded; '
                     'compare complete Heavy16 separately to include deferred work.'}


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('trace_directory', type=Path)
    args = parser.parse_args()
    print(json.dumps(summarize(args.trace_directory), indent=2))
