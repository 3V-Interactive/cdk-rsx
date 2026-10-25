#![cfg_attr(target_arch = "wasm64", feature(simd_wasm64))]
mod dense;
#[cfg(target_arch = "wasm64")]
mod wasm;
#[cfg(test)]
mod tests {
    use super::dense::Dense;
    use cdk_rsx_store::{
        collections::{map::Map, sequence::Deque},
        memory::VecMemory,
        *,
    };
    #[test]
    fn scalar_collections_and_reuse() {
        let mut s = Dense::new(VecMemory::new()).unwrap();
        let map = Map::<u64, u64>::new(&mut s).unwrap();
        let q = Deque::<u64>::new(&mut s).unwrap();
        for k in 0..10000 {
            map.put(&mut s, k, k * 3).unwrap();
            q.push_back(&mut s, k).unwrap();
        }
        for k in 0..10000 {
            assert_eq!(map.get(&s, &k).unwrap(), Some(k * 3));
            assert_eq!(q.get(&s, k).unwrap(), Some(k));
        }
        let high = s.bytes();
        for k in 0..10000 {
            assert!(map.remove(&mut s, &k).unwrap());
            assert_eq!(q.pop_front(&mut s).unwrap(), Some(k));
        }
        for k in 0..10000 {
            map.put(&mut s, k, k * 3).unwrap();
            q.push_back(&mut s, k).unwrap();
        }
        assert!(s.reused > 1000);
        assert!(s.bytes() < high + 65536);
        for k in 0..10000 {
            assert_eq!(map.get(&s, &k).unwrap(), Some(k * 3));
            assert_eq!(q.get(&s, k).unwrap(), Some(k));
        }
    }
    #[test]
    fn stale_owner_bounds_and_zero() {
        let mut s = Dense::new(VecMemory::new()).unwrap();
        let a = s.create(1, 1).unwrap();
        let b = s.create(1, 1).unwrap();
        let block = s.alloc(a, 10).unwrap();
        s.write_block(a, block, 0, &[1; 10]).unwrap();
        assert!(s.read_block(b, block, 0, &mut [0; 1]).is_err());
        assert!(s.read_block(a, block, 10, &mut [0; 1]).is_err());
        s.free(a, block).unwrap();
        let next = s.alloc(a, 10).unwrap();
        assert!(s.read_block(a, block, 0, &mut [0; 1]).is_err());
        let mut out = [1; 10];
        s.read_block(a, next, 0, &mut out).unwrap();
        assert_eq!(out, [0; 10]);
        assert_eq!(s.block_len(a, next).unwrap(), 10);
    }
}
