use cdk_rsx_collections::hylix::{self, Blob, Key, Map, Shared, ownership};
use cdk_rsx_engine_hylix::{Codec, HylixValue};
include!("support_hylix/counting.rs");

thread_local! {
    static VALUE_DECODES: Cell<usize> = const { Cell::new(0) };
    static VALUE_RETIRES: Cell<usize> = const { Cell::new(0) };
}

struct Value(Blob);
impl Codec for Value {
    const __CODEC_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!();
    const SIZE: usize = Blob::SIZE;

    fn encode(&self, out: &mut [u8]) {
        self.0.encode(out);
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        VALUE_DECODES.set(VALUE_DECODES.get() + 1);
        Blob::decode(bytes).map(Self)
    }
}
// SAFETY: the one owning field transfers and retires exactly once. Decoded
// snapshots have inert ordinary Drop, as required by HylixValue.
unsafe impl HylixValue for Value {
    fn retire(self, storage: &mut dyn Storage) -> Result<()> {
        VALUE_RETIRES.set(VALUE_RETIRES.get() + 1);
        self.0.retire(storage)
    }
}

#[test]
fn explicit_presence_searches_multilevel_tree_without_decoding_or_retiring_values() {
    const ROWS: u64 = 1024;
    let mut storage = Counted::fresh();
    let mut map = Map::<u64, Value>::new();
    using(&mut storage, || {
        for id in (0..ROWS).map(|i| i * 719 % ROWS) {
            assert!(
                map.insert(id * 2, Value(Blob::from_slice(&id.to_le_bytes())))
                    .is_none()
            );
        }
        Ok(())
    })
    .unwrap();
    let saved = encode(&map);
    map = decode(&saved).unwrap();
    storage.snapshot();
    storage.reset_measurement();
    VALUE_DECODES.set(0);
    VALUE_RETIRES.set(0);
    let before = storage.counts.clone();
    using_read(&storage, || {
        for id in 0..ROWS {
            assert!(map.contains_by(|saved| saved.cmp(&(id * 2))));
            assert!(!map.contains_by(|saved| saved.cmp(&(id * 2 + 1))));
        }
        assert!(!map.contains_by(|saved| saved.cmp(&u64::MAX)));
        assert_eq!(
            VALUE_DECODES.get(),
            0,
            "presence must not run a value codec"
        );
        assert_eq!(VALUE_RETIRES.get(), 0);
        assert!(map.contains_key(&314));
        assert_eq!(
            VALUE_DECODES.get(),
            1,
            "the existing key API retains its ordinary read path"
        );
        assert_eq!(
            map.get(&314).unwrap().0.to_transient(),
            157u64.to_le_bytes()
        );
        assert_eq!(
            VALUE_DECODES.get(),
            2,
            "ordinary get is the positive decode control"
        );
        Ok(())
    })
    .unwrap();
    assert_eq!(encode(&map), saved);
    assert_eq!(storage.counts.allocated, before.allocated);
    assert_eq!(storage.counts.retired, before.retired);
    assert_eq!(storage.counts.bytes, before.bytes);
    assert_eq!(storage.io.get().writes, 0);
    VALUE_RETIRES.set(0);
    using(&mut storage, || {
        hylix::retire(map);
        Ok(())
    })
    .unwrap();
    assert_eq!(VALUE_RETIRES.get(), ROWS as usize);
    storage.assert_empty();
}

#[test]
fn explicit_presence_accepts_borrowed_stable_string_keys() {
    let mut storage = Counted::fresh();
    let mut map = Map::<hylix::String, Value>::new();
    using(&mut storage, || {
        for id in 0..128 {
            assert!(
                map.insert(
                    hylix::String::from_str(&format!("member-{id:04}")),
                    Value(Blob::from_slice(b"owning value")),
                )
                .is_none()
            );
        }
        Ok(())
    })
    .unwrap();
    VALUE_DECODES.set(0);
    VALUE_RETIRES.set(0);
    using_read(&storage, || {
        for id in 0..128 {
            let key = format!("member-{id:04}");
            assert!(map.contains_by(|saved| saved.compare(key.as_str(), &storage)));
        }
        assert!(!map.contains_by(|saved| saved.compare("member-0128", &storage)));
        assert!(!map.contains_by(|saved| saved.compare("before", &storage)));
        assert_eq!((VALUE_DECODES.get(), VALUE_RETIRES.get()), (0, 0));
        Ok(())
    })
    .unwrap();
    using(&mut storage, || {
        hylix::retire(map);
        Ok(())
    })
    .unwrap();
    assert_eq!(VALUE_RETIRES.get(), 128);
    storage.assert_empty();
}
