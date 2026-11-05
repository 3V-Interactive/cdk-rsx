"""Pinned exact small-slot release body; no enclosing allocator theorem."""
import hashlib


FRAGMENT_SHA256 = '5d028e9870ecf6f3417ff39ca3c70c14560ec5b7b7f7bfed45bcde8a3e5d7b6c'
LIST_HELPERS_SHA256 = '29fbd071a1d82b6bfe3d24828039f44a16857dc6855850db7144722b0b72b345'
PREFIX_SHA256 = 'cf33a5081acd48d783186cb646a6ca8271673520d354eccb9d0feead7b385ecf'
TAIL_SHA256 = 'd7e9921ed041245433c20a7a232714b7ee22e4524a4122f67a354e390d05d9bc'
FINAL_TAIL_SHA256 = 'f44ea275a1bdd460f04bd6e30695d4798bc129a568538e560f303fd3f90e8fc7'


def between(source, start, end):
    if source.count(start) != 1 or source.count(end) != 1:
        raise RuntimeError('Slab release fragment anchors changed or are ambiguous')
    begin = source.index(start)
    finish = source.index(end, begin)
    return source[begin:finish]


def stage(source, *, receiver='AllocatorHeap'):
    if receiver not in ('AllocatorHeap', 'BoundaryHeap'):
        raise RuntimeError('Unreviewed slab release receiver context')
    release = between(source, b'    pub unsafe fn release(',
                      b'    /// Reallocate without changing the old allocation on failure.')
    fragment = between(release,
        b'            unsafe {\n                let was_full = (*slab).live as usize == slots(class);',
        b'        } else {\n            let (count, _) = run_geometry(layout)')
    if not fragment.endswith(b'            }\n'):
        raise RuntimeError('Slab release fragment no longer ends at the small-path boundary')
    digest = hashlib.sha256(fragment).hexdigest()
    if digest != FRAGMENT_SHA256:
        raise RuntimeError('Slab release fragment changed without source review')
    wrapper = (b'\n#[cfg(kani)] impl<const B: usize, const P: usize> ' + receiver.encode() + b'<B, P> {\n'
               b'    unsafe fn proof_small_release(&mut self, source: &mut impl PageSource, '
               b'pointer: *mut u8, slab: *mut Slab, class: usize) {\n'
               + fragment + b'    }\n}\n')
    if wrapper.count(fragment) != 1:
        raise RuntimeError('Slab release wrapper changed the selected source bytes')
    return wrapper, {'sha256': digest, 'bytes': len(fragment),
                     'receiver': receiver,
                     'scope': 'exact small-release unsafe body; caller provides slab/class/pointer'}


def boundary_helpers(source):
    helpers = between(source, b'    unsafe fn link_slab(', b'    unsafe fn acquire_span(')
    if hashlib.sha256(helpers).hexdigest() != LIST_HELPERS_SHA256:
        raise RuntimeError('Slab list helpers changed without source review')
    return (b'impl<const B: usize, const P: usize> BoundaryHeap<B, P> {\n'
            + helpers + b'}\n')


def nonfinal(source):
    # Pin the complete body/guard as well as both selected contiguous blocks.
    wrapper, receipt = stage(source)
    prefix = between(wrapper,
        b'                let was_full = (*slab).live as usize == slots(class);',
        b'                if (*slab).live == 0 {')
    tail = between(wrapper, b'                    let index = (pointer.addr()',
                   b'                }\n            }\n')
    if not prefix.endswith(b'                (*slab).live -= 1;\n') or not tail.endswith(b'                    }\n'):
        raise RuntimeError('Nonfinal slab release path boundaries changed')
    if hashlib.sha256(prefix).hexdigest() != PREFIX_SHA256 or hashlib.sha256(tail).hexdigest() != TAIL_SHA256:
        raise RuntimeError('Nonfinal slab release path changed without source review')
    path = (b'\n#[cfg(kani)] impl<const B: usize, const P: usize> AllocatorHeap<B, P> {\n'
            b'    unsafe fn proof_release_prefix(&mut self, slab: *mut Slab, class: usize) -> bool {\n'
            b'        unsafe {\n' + prefix + b'            was_full\n        }\n    }\n'
            b'    unsafe fn proof_release_nonfinal_tail(&mut self, pointer: *mut u8, slab: *mut Slab, '
            b'class: usize, was_full: bool) {\n        unsafe {\n' + tail + b'        }\n    }\n}\n')
    if path.count(prefix) != 1 or path.count(tail) != 1:
        raise RuntimeError('Nonfinal slab path wrapper changed selected source bytes')
    return path, {**receipt, 'prefix_sha256': PREFIX_SHA256, 'tail_sha256': TAIL_SHA256,
                  'scope': 'actual nonfinal path: decrement prefix then guarded else tail; caller proves live>0 between blocks'}


def final_boundary(source):
    wrapper, receipt = stage(source, receiver='BoundaryHeap')
    prefix = between(wrapper,
        b'                let was_full = (*slab).live as usize == slots(class);',
        b'                if (*slab).live == 0 {')
    tail = between(wrapper, b'                    if !was_full {', b'                } else {')
    if hashlib.sha256(prefix).hexdigest() != PREFIX_SHA256 or hashlib.sha256(tail).hexdigest() != FINAL_TAIL_SHA256:
        raise RuntimeError('Final slab release path changed without source review')
    if not tail.endswith(b'                    self.release_span(source, slab.cast(), span_order(class));\n'):
        raise RuntimeError('Final slab dispatch boundary changed')
    path = (b'\n#[cfg(kani)] impl<const B: usize, const P: usize> BoundaryHeap<B, P> {\n'
            b'    unsafe fn proof_release_prefix(&mut self, slab: *mut Slab, class: usize) -> bool {\n'
            b'        unsafe {\n' + prefix + b'            was_full\n        }\n    }\n'
            b'    unsafe fn proof_release_final_tail(&mut self, source: &mut impl PageSource, '
            b'slab: *mut Slab, class: usize, was_full: bool) {\n        unsafe {\n'
            + tail + b'        }\n    }\n}\n')
    if path.count(prefix) != 1 or path.count(tail) != 1:
        raise RuntimeError('Final slab path wrapper changed selected source bytes')
    return path, {**receipt, 'prefix_sha256': PREFIX_SHA256, 'tail_sha256': FINAL_TAIL_SHA256,
                  'scope': 'conditional final dispatch-only path; caller proves live==0 between prefix and then tail'}
