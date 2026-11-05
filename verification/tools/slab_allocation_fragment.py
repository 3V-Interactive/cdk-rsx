"""Exact contiguous partial-slab allocation body, with a reviewed source pin.

This is the slot-selection/update/unlink/return fragment, not fresh span
acquisition, layout classification or the complete allocate method.
"""
import hashlib


FRAGMENT_SHA256 = 'a968d01ddba11ebc274c7f68bb33afd32c643b9e17bdc790051fd05c98584a06'


def between(source, start, end):
    if source.count(start) != 1 or source.count(end) != 1:
        raise RuntimeError('Slab allocation fragment anchors changed or are ambiguous')
    begin = source.index(start)
    finish = source.index(end, begin)
    return source[begin:finish]


def stage(source):
    method = between(source, b'    pub unsafe fn allocate(', b'    /// `pointer` and `layout` must identify a live allocation')
    fragment = between(method, b'            let stride = stride(class);',
                       b'        } else {\n            let Some((count, alignment))')
    if not fragment.endswith(b'            }\n'):
        raise RuntimeError('Slab allocation fragment no longer ends at slot return')
    digest = hashlib.sha256(fragment).hexdigest()
    if digest != FRAGMENT_SHA256:
        raise RuntimeError('Slab allocation fragment changed without source review')
    wrapper = (b'\n#[cfg(kani)] impl<const B: usize, const P: usize> AllocatorHeap<B, P> {\n'
               b'    unsafe fn proof_partial_allocate(&mut self, slab: *mut Slab, class: usize) -> *mut u8 {\n'
               + fragment + b'    }\n}\n')
    if wrapper.count(fragment) != 1:
        raise RuntimeError('Slab allocation wrapper does not preserve exact selected bytes')
    return wrapper, {'sha256': digest, 'bytes': len(fragment),
                     'scope': 'partial-slab slot selection, header update, full unlink and returned pointer'}
