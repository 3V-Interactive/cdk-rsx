use cdk_rsx_collections::nyxus::{Box, Map, NyxusData, Queue, Rc, Set, String, Vec};
use cdk_rsx_engine_nyxus::contains;
use core::hash::{Hash, Hasher};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, NyxusData)]
struct Data {
    entries: Map<String, Box<u64>>,
    values: Vec<Rc<Vec<u64>>>,
    queue: Queue<u64>,
    selected: Set<u64>,
}
fn owned<T>(value: &T) {
    let p = core::ptr::from_ref(value).addr();
    assert!(contains(p..p + size_of::<T>()));
}
#[test]
fn nested_growth_split_serde_and_drop_keep_every_owned_buffer_in_nyxus() {
    let mut data = Data {
        entries: Map::new(),
        values: Vec::new(),
        queue: Queue::new(),
        selected: Set::new(),
    };
    for n in 0..512 {
        data.entries
            .insert(format!("key{n:04}").into(), Box::new(n));
        let value = Rc::new([n, n + 1, n + 2].into_iter().collect::<Vec<_>>());
        data.values.push(value.clone());
        data.values.push(value);
        data.queue.push_back(n);
        data.selected.insert(n);
    }
    assert!(Rc::ptr_eq(&data.values[0], &data.values[1]));
    for (key, value) in &data.entries {
        owned(&**value);
        assert!(contains(
            key.as_ptr().addr()..key.as_ptr().addr() + key.len()
        ));
    }
    for value in &data.values {
        owned(&**value);
        assert!(contains(
            (**value).as_ptr().addr()..(**value).as_ptr().addr() + value.len() * 8
        ));
    }
    let mut tail = data.queue.split_off(256);
    assert_eq!(tail.pop_front(), Some(256));
    data.queue.append(&mut tail);
    let mut high = data.entries.split_off("key0256");
    assert_eq!(high.len(), 256);
    data.entries.append(&mut high);
    let mut selected = data.selected.split_off(&256);
    data.selected.append(&mut selected);
    let wire = serde_json::to_vec(&data).unwrap(); // ordinary transient output
    let restored: Data = serde_json::from_slice(&wire).unwrap();
    assert_eq!(restored, data);
    // Serde is a by-value transport adapter, not a raw Nyxus image. It does
    // not promise to preserve Rc alias identity, like ordinary serde for std Rc.
    assert!(!Rc::ptr_eq(&restored.values[0], &restored.values[1]));
    for value in &restored.values {
        assert!(contains(
            (**value).as_ptr().addr()..(**value).as_ptr().addr() + value.len() * 8
        ));
    }
    assert_eq!(restored.entries.get("key0007").map(|v| **v), Some(7));
}
#[derive(Clone, NyxusData)]
struct Recursive<T: NyxusData> {
    value: T,
    next: Option<Rc<Self>>,
}
#[derive(NyxusData)]
enum Choice {
    Leaf(u64),
    Children(Vec<Rc<Choice>>),
}
#[test]
fn recursive_records_enums_and_immutable_rc_keep_standard_ownership() {
    let leaf = Rc::new(Recursive {
        value: 7u64,
        next: None,
    });
    let weak = Rc::downgrade(&leaf);
    let mut root = Rc::new(Recursive {
        value: 9,
        next: Some(leaf.clone()),
    });
    let root_alias = root.clone();
    assert_eq!(Rc::strong_count(&root), 2);
    Rc::make_mut(&mut root).value = 10;
    assert_eq!(root.value, 10);
    assert_eq!(root_alias.value, 9);
    assert!(!Rc::ptr_eq(&root, &root_alias));
    assert_eq!(Rc::strong_count(&leaf), 3);
    assert!(Rc::ptr_eq(root.next.as_ref().unwrap(), &leaf));
    drop(root);
    drop(root_alias);
    assert_eq!(Rc::strong_count(&leaf), 1);
    assert_eq!(weak.upgrade().unwrap().value, 7);
    drop(leaf);
    assert!(weak.upgrade().is_none());
    let tree = Choice::Children(Vec::from([Rc::new(Choice::Leaf(3))]));
    let Choice::Children(children) = tree else {
        panic!()
    };
    assert!(matches!(&*children[0], Choice::Leaf(3)));
}
#[test]
fn nyxus_utf8_and_borrowed_key_hash_match_standard_str() {
    let mut text = String::from("aλ🌍");
    assert_eq!(text.pop(), Some('🌍'));
    text.push('é');
    assert_eq!(text.as_str(), "aλé");
    text.truncate(3);
    assert_eq!(text, "aλ");
    let invalid = String::from_utf8(Vec::from([0xffu8, 0]));
    assert_eq!(invalid.unwrap_err().into_bytes().as_slice(), [0xff, 0]);
    let mut owned = std::collections::hash_map::DefaultHasher::new();
    text.hash(&mut owned);
    let mut borrowed = std::collections::hash_map::DefaultHasher::new();
    text.as_str().hash(&mut borrowed);
    assert_eq!(owned.finish(), borrowed.finish());
    let mut transient = std::collections::HashMap::new();
    transient.insert(text, 4);
    assert_eq!(transient.get("aλ"), Some(&4));
}

#[derive(NyxusData)]
struct Identity {
    subject: ic_principal::Principal,
}
#[test]
fn pinned_inline_principal_is_admitted_without_an_opaque_heap_exception() {
    let mut principals = Map::new();
    for length in 0..=ic_principal::Principal::MAX_LENGTH_IN_BYTES {
        let bytes = [length as u8; 29];
        let value = Identity {
            subject: ic_principal::Principal::from_slice(&bytes[..length]),
        };
        principals.insert(value.subject, length as u64);
    }
    for (principal, length) in &principals {
        assert_eq!(principal.as_slice().len() as u64, *length);
        assert!(
            principal
                .as_slice()
                .iter()
                .all(|&byte| byte == *length as u8)
        );
    }
    assert_eq!(principals.len(), 30);
}
