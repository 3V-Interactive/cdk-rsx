"""Fresh actual-source bitmap primitive import; never a whole allocator assumption."""
from pathlib import Path
import hashlib
import re

import buddy_numeric
import kani

ROOT = kani.ROOT
IMPORT = ROOT / 'verification/proofs/allocator/creusot/clear.rs'
SUPPORT = ROOT / 'verification/proofs/allocator/kani/buddy_support.rs'
SUITES = ('buddy', 'buddy-negative')
IMPORT_SHA256 = '0494d91bb4453b4d00b3bbb1614ee57d2ec2ffe8e7f33d11fb15c01b69de4ac9'
SUPPORT_SHA256 = '2f9798f8c5030b490cd6dd2235101a051a46578aa110fcb0f36ed1c6f4f23579'
INPUTS = [Path(__file__), IMPORT, SUPPORT,
          ROOT / 'verification/proofs/allocator/kani/buddy.rs',
          ROOT / 'verification/proofs/allocator/kani/buddy_negative.rs',
          *buddy_numeric.INPUTS]


def audit():
    buddy_numeric.audit()
    kani.require(kani.sha(IMPORT) == IMPORT_SHA256, 'Unreviewed bitmap import contract/model')
    kani.require(kani.sha(SUPPORT) == SUPPORT_SHA256, 'Native bitmap field/model mapping changed')
    text = IMPORT.read_text()
    kani.require(re.findall(r'#\[trusted\]', text) == ['#[trusted]']
                 and text.count('unsafe fn clear_free_import(') == 1,
                 'Bitmap import contains an extra trusted algorithm')
    # Match the full body, preserving the projected word loan and its last use.
    from provider_resource import complete_item
    source = complete_item(buddy_numeric.PRODUCT.read_text(), 'unsafe fn clear_free(')
    wrapper = complete_item(text, 'pub(super) unsafe fn clear_free_import(')
    source_body = source[source.index('{'):]
    wrapper_body = wrapper[wrapper.index('{'):]
    kani.require(source_body == wrapper_body, 'Native bitmap imported body differs from actual source')


def qualify(output, extra):
    return buddy_numeric.qualify(output, extra, inputs=INPUTS, suites=SUITES,
        auditor=audit, filename='bitmap-bridge.json')


def verify(ticket, output, paths):
    return buddy_numeric.verify(ticket, output, paths, suites=SUITES, auditor=audit)
