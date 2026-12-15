// Compiled inside a private copy of pinned lean_xmss::scheme. Only the
// randomizer search runs on the GPU. Recheck its candidate with CPU Keccak.
const _: () = assert!(DIGEST_INPUT_LEN == 122 && RANDOMIZER_LEN == 18 && TARGET_SUM == 147);

impl LeanXmssExpandedSecretKey {
    pub fn first_block(&self, msg: &Message, e: LeafIndex) -> [u8; 136] {
        assert!(self.leaf_indices().contains(&e));
        let pp = &self.public_key.public_param;
        let root = &self.public_key.merkle_root;
        let first = first_randomizer(&self.sk_prf, pp, e, msg);
        let mut block = [0; 136];
        let input = digest_input(&first, pp, root, e, msg);
        block[..input.len()].copy_from_slice(&input);
        block[input.len()] = keccak256::PAD_FIRST;
        block[135] = keccak256::PAD_LAST;
        block
    }

    pub fn sign_at(&self, msg: &Message, e: LeafIndex, c: u64) -> LeanXmssSignature {
        assert!(self.leaf_indices().contains(&e));
        assert!(c < MAX_RANDOMIZER_TRIALS);
        let pp = &self.public_key.public_param;
        let root = &self.public_key.merkle_root;
        let first = first_randomizer(&self.sk_prf, pp, e, msg);
        let randomizer = randomizer_plus(&first, c);
        let digits =
            codeword(&message_digest(&randomizer, pp, root, e, msg)).expect("bad GPU counter");
        LeanXmssSignature {
            leaf_index: e,
            randomizer,
            chain_values: wots_open(pp, &self.key_seed, e, &digits),
            path: self.tree.path(pp, &self.key_seed, e),
        }
    }
}
