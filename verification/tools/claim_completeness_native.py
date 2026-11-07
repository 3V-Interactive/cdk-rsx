#!/usr/bin/env python3
"""Execute committed-fit reachability cases against the complete production Pool."""
from pathlib import Path
import datetime
import fcntl
import json
import uuid

import creusot
import native_witness
import run_receipt

FIXTURE = creusot.VERIFY / 'proofs/page-pool/native/claim_behaviors.rs'
SENTINEL = 'CLAIM_COMPLETENESS_NATIVE_OK'


def run():
    checkout = run_receipt.checkout(creusot.ROOT)
    paths = tuple(dict.fromkeys((FIXTURE, creusot.PRODUCT, Path(__file__),
        Path(creusot.__file__), Path(run_receipt.__file__), *native_witness.INPUTS)))
    sources = native_witness.snapshot(paths)
    output = creusot.TEMP / ('claim-native-' + datetime.datetime.now(datetime.timezone.utc).strftime('%Y%m%dT%H%M%SZ')
                             + '-' + uuid.uuid4().hex[:8])
    ticket = native_witness.qualify(output, ((FIXTURE, SENTINEL),), paths, sources)
    creusot.require(run_receipt.checkout(creusot.ROOT) == checkout, 'Native claim checkout changed')
    native_witness.verify(ticket, ((FIXTURE, SENTINEL),), paths, sources)
    print(json.dumps({'suite': 'claim-completeness-native', 'output': str(output),
        'checkout': checkout, 'scope': 'executed native64 real Pool witnesses; not a universal provider theorem'}, indent=2))
    return output


if __name__ == '__main__':
    with creusot.cache_lease():
        creusot.TEMP.mkdir(exist_ok=True)
        with (creusot.TEMP / '.claim-native.lock').open('w') as lease:
            fcntl.flock(lease, fcntl.LOCK_EX | fcntl.LOCK_NB)
            run()
