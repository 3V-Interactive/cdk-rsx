"""Exact components, conditional on slot/cell binding; not a whole path.

Enclosing bodies/guards are pinned too. Pop's two statements are separated in
production by the explicitly omitted pointer calculation. All other components
are contiguous. The integrating owned-span proof must bind cells and indices.
"""
import hashlib
import slab_allocation_fragment as allocation
import slab_release_fragment as release

PINS = {
    'pop_index': '25761afd246afccffc685eedb372a1ae6e89040e376388abb929512c7d312af0',
    'pop_word': '44402cdebd77a19a959c74d71f1c4e85a2a72234969333c156c3de9cbfd1e9a6',
    'bump': '638385674c80a94a28bd13b1172af4e45c6486a86c4a66191585ac6aea1ef462',
    'allocated': '4e84b700abb9f6c89095469c8b09f0d1603e0fc9eaa927e84b303484b2e2f175',
    'release_prefix': 'cf33a5081acd48d783186cb646a6ca8271673520d354eccb9d0feead7b385ecf',
    'released': '4d9054dfdb8a131dc4355a5c5a92d9c6c9e6fc473032dbc10dbc79576a304abe',
}

def stage(source):
    _, allocation_info = allocation.stage(source)
    _, release_info = release.nonfinal(source)
    blocks = {
        'pop_index': b'                    index = (*slab).free;\n',
        'pop_word': b'                    (*slab).free = cell.cast::<u16>().read();\n',
        'bump': allocation.between(source, b'                    index = (*slab).bump;',
                                  b'                }\n                (*slab).live += 1;'),
        'allocated': allocation.between(source, b'                (*slab).live += 1;',
            b'                slab.cast::<u8>().add(SLAB_HEADER + index as usize * stride)'),
        'release_prefix': release.between(source,
            b'                let was_full = (*slab).live as usize == slots(class);',
            b'                if (*slab).live == 0 {'),
        'released': release.between(source, b'                    pointer.cast::<u16>().write((*slab).free);',
            b'                }\n            }\n        } else {\n            let (count, _) = run_geometry(layout)'),
    }
    for name, block in blocks.items():
        if source.count(block) != 1 or hashlib.sha256(block).hexdigest() != PINS[name]:
            raise RuntimeError('Slab component source boundary/hash drift: ' + name)
    def method(name, args, body, result=b''):
        return (b'    unsafe fn ' + name + b'(&mut self, ' + args + b')' + result + b' {\n'
                b'        unsafe {\n' + body + b'        }\n    }\n')
    wrapper = b'\n#[cfg(kani)] impl<const B: usize, const P: usize> AllocatorHeap<B, P> {\n'
    wrapper += method(b'proof_chain_pop', b'slab: *mut Slab, cell: *mut u8',
        b'            let index;\n' + blocks['pop_index'] + blocks['pop_word'] + b'            index\n', b' -> u16')
    wrapper += method(b'proof_chain_bump', b'slab: *mut Slab',
        b'            let index;\n' + blocks['bump'] + b'            index\n', b' -> u16')
    wrapper += method(b'proof_chain_allocated', b'slab: *mut Slab, class: usize', blocks['allocated'])
    wrapper += method(b'proof_chain_release_prefix', b'slab: *mut Slab, class: usize',
        blocks['release_prefix'] + b'            was_full\n', b' -> bool')
    wrapper += method(b'proof_chain_released',
        b'slab: *mut Slab, pointer: *mut u8, index: usize, class: usize, was_full: bool', blocks['released'])
    wrapper += b'}\n'
    for block in blocks.values():
        if wrapper.count(block) != 1: raise RuntimeError('Slab component wrapper changed exact bytes')
    return wrapper, {'allocation': allocation_info, 'release': release_info, 'components': PINS,
        'scope': 'conditional exact scalar/owned-u16 components; pop pointer calculation, returned pointer and release index calculation omitted; caller binds cells/index to owned span; NOT whole-path proof'}
