// Typed compact node representation used by the bounded resource instance.
use super::*;
    pub struct Map<K: HylixValue, V: HylixValue> { pub(super) root: Block, pub(super) len: u64, pub(super) marker: PhantomData<fn() -> (K, V)> }
    impl<K: HylixValue, V: HylixValue> Map<K, V> {
        pub(super) fn capacity() -> usize { Self::CAPACITY }
        pub fn new() -> Self { Self { root: Block::NULL, len: 0, marker: PhantomData } }
        fn read_encoded(storage: &mut dyn Storage, block: Block) -> Result<EncodedNode> { storage.read(block) }
        fn key_at(node: &EncodedNode, index: usize) -> Result<K> { Ok(K::unpack(node.keys[index])) }
        fn value_at(node: &EncodedNode, index: usize) -> Result<V> { take_row(node, index); Ok(V::unpack(node.values[index])) }
        fn child_at(node: &EncodedNode, index: usize) -> Result<Option<Block>> { Ok(Some(node.children[index])) }
        fn allocate_node(storage: &mut dyn Storage, node: &Node<K, V>) -> Result<Block> {
            model_node_fit(node.entries.len() <= Self::CAPACITY && (node.children.is_empty() || node.children.len() == node.entries.len() + 1));
            let mut encoded = empty_node(); encoded.leaf = node.children.is_empty(); encoded.count = node.entries.len();
            for (i, (key, value)) in node.entries.iter().enumerate() { encoded.keys[i] = key.pack(); encoded.values[i] = value.pack(); }
            for (i, child) in node.children.iter().enumerate() { encoded.children[i] = *child; }
            storage.allocate(encoded)
        }
    }
    pub fn seed(keys: [u8; 5], fields: [u8; 5]) -> Map<u8, Old> {
        let mut left = Node::leaf(); let mut right = Node::leaf();
        for i in 0..2 { left.entries.push((keys[i], Old { scalar: fields[i], moved: i as u8, retired: i as u8 + 5 })); }
        for i in 3..5 { right.entries.push((keys[i], Old { scalar: fields[i], moved: i as u8, retired: i as u8 + 5 })); }
        let a = must(with_storage(|s| Map::allocate_node(s, &left)));
        let b = must(with_storage(|s| Map::allocate_node(s, &right)));
        let mut root = Node::leaf(); root.entries.push((keys[2], Old { scalar: fields[2], moved: 2, retired: 7 })); root.children.push(a); root.children.push(b);
        Map { root: must(with_storage(|s| Map::allocate_node(s, &root))), len: 5, marker: PhantomData }
    }
    pub fn rows<V: HylixValue>(map: &Map<u8, V>) -> std::vec::Vec<(u8, V)> {
        let mut out = std::vec::Vec::new(); let node = must(with_storage(|s| s.read(map.root)));
        if node.leaf {
            for i in 0..5 { if i < node.count { out.push((node.keys[i][0], V::unpack(node.values[i]))); } }
        } else {
            for i in 0..4 { if i <= node.count {
                let child = must(with_storage(|s| s.read(node.children[i])));
                for j in 0..5 { if j < child.count { out.push((child.keys[j][0], V::unpack(child.values[j]))); } }
                if i < node.count { out.push((node.keys[i][0], V::unpack(node.values[i]))); }
            } }
        }
        out
    }
    pub fn retire<V: HylixValue>(map: Map<u8, V>) {
        let node = must(with_storage(|s| s.read(map.root)));
        if !node.leaf { for i in 0..4 { if i <= node.count {
            let child = must(with_storage(|s| s.read(node.children[i])));
            for j in 0..5 { if j < child.count { must(with_storage(|s| V::unpack(child.values[j]).retire(s))); } }
            must(with_storage(|s| s.deallocate(node.children[i])));
        } } }
        for j in 0..5 { if j < node.count { must(with_storage(|s| V::unpack(node.values[j]).retire(s))); } }
        must(with_storage(|s| s.deallocate(map.root)));
    }
