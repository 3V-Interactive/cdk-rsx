"""Fail-closed extraction of contiguous production buddy metadata transitions.

Only wrappers are added. The selected source bytes, including all pointer/index
arithmetic and loop bodies, are never rewritten. This checks local fragments;
it does not claim to prove the enclosing allocator methods.
"""
import hashlib


def unique_between(source, start, end):
    if source.count(start) != 1 or source.count(end) != 1:
        raise RuntimeError('Buddy source fragment anchors changed or are ambiguous')
    begin = source.index(start)
    finish = source.index(end, begin)
    return source[begin:finish]


def stage(source, kind='split'):
    if kind == 'coalesce':
        release = unique_between(source, b'    unsafe fn release_span(', b'    unsafe fn rebin_page(')
        fragment = unique_between(release, b'            while order + 1 < ORDERS {',
                                  b'            self.rebin_page(page, previous_bin);')
        if not fragment.endswith(b'            set_free(page, offset, order);\n'):
            raise RuntimeError('Buddy coalesce fragment no longer ends at free insertion')
        wrapper = (b'\n#[cfg(kani)] unsafe fn proof_release_metadata('
                   b'page: *mut PageHeader, mut offset: usize, mut order: usize) -> (usize, usize) {\n'
                   b'    unsafe {\n' + fragment + b'            (offset, order)\n    }\n}\n')
        if wrapper.count(fragment) != 1:
            raise RuntimeError('Buddy wrapper does not preserve the complete source fragment')
        return wrapper, {'releaseMetadata': {
            'sha256': hashlib.sha256(fragment).hexdigest(), 'bytes': len(fragment),
            'scope': 'contiguous coalesce/free-insertion fragment; excludes pointer recovery, live counter, page return and bins',
        }}
    if kind != 'split':
        raise RuntimeError('Unknown buddy source fragment')
    acquire = unique_between(source, b'    unsafe fn acquire_span(', b'    unsafe fn release_span(')
    split = unique_between(acquire,
        b'            let mut found = ((*page).available',
        b'            self.rebin_page(page, previous_bin);')
    if not split.endswith(b'            (*page).live_spans += 1;\n'):
        raise RuntimeError('Buddy split fragment no longer ends at live accounting')
    wrapper = (b'\n#[cfg(kani)] unsafe fn proof_acquire_metadata('
               b'page: *mut PageHeader, order: usize) -> usize {\n    unsafe {\n'
               + split + b'            offset\n    }\n}\n')
    if wrapper.count(split) != 1:
        raise RuntimeError('Buddy wrapper does not preserve the complete source fragment')
    return wrapper, {'acquireMetadata': {
        'sha256': hashlib.sha256(split).hexdigest(), 'bytes': len(split),
        'scope': 'contiguous selection/split/live-counter fragment; excludes page acquisition, bins and returned pointer',
    }}
