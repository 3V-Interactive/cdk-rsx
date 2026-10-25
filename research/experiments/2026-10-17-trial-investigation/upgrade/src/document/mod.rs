pub mod memory;

use cdk_rsx_collections::blob::Blob;
use cdk_rsx_store::codec::{BoundedBytes, BoundedString, BoundedVec};
use cdk_rsx_store::module::ModuleRef;
use cdk_rsx_store::{Codec, Result, Storage, StoreRead, StoreWrite};
use serde_json::{Value, json};

pub fn new(tx: &mut impl StoreWrite, id: u64) -> Result<memory::v1::MemoryHandle> {
    Ok(memory::v1::MemoryHandle {
        inner: ModuleRef::new_in(tx, Storage::Stable, |tx| {
            Ok(memory::v1::State {
                id,
                title: BoundedString::new("document")?,
                path: BoundedString::new(format!("/docs/{id}"))?,
                owner: BoundedBytes::new([9; 29])?,
                editors: BoundedVec::default(),
                version: 1,
                content: Blob::new(tx, &[73; 1024])?,
                pending: None,
                pending_expected: 0,
            })
        })?,
    })
}

pub fn inspect_v1(read: &impl StoreRead, h: memory::v1::MemoryHandle) -> Result<(Blob, Value)> {
    let value = h.inner.get(read)?;
    Ok((
        value.content,
        crate::object_profile(read, h.inner.resource(), &value)?,
    ))
}

pub fn verify_v2(read: &impl StoreRead, h: memory::v2::MemoryHandle, blob: Blob) -> Result<Value> {
    let value = h.inner.get(read)?;
    assert_eq!(value.content, blob);
    assert_eq!(value.summary, None);
    let mut bytes = [0; 1024];
    assert_eq!(value.content.read_range(read, 0, &mut bytes)?, 1024);
    assert_eq!(bytes, [73; 1024]);
    crate::object_profile(read, h.inner.resource(), &value)
}

pub fn verify_v3(read: &impl StoreRead, h: memory::v3::MemoryHandle, blob: Blob) -> Result<Value> {
    let value = h.inner.get(read)?;
    assert_eq!(value.content, blob);
    assert_eq!(value.summary_note, None);
    let mut bytes = [0; 1024];
    assert_eq!(value.content.read_range(read, 0, &mut bytes)?, 1024);
    assert_eq!(bytes, [73; 1024]);
    crate::object_profile(read, h.inner.resource(), &value)
}

pub fn layouts() -> Value {
    json!({
        "v1": crate::layout::<memory::v1::State>(),
        "v2": crate::layout::<memory::v2::State>(),
        "v3": crate::layout::<memory::v3::State>(),
        "none_summary_canonical_bytes": cdk_rsx_store::codec::to_bytes(&None::<BoundedString<256>>).unwrap().len(),
        "summary_object_bytes": <Option<BoundedString<256>> as Codec>::OBJECT_SIZE,
    })
}

pub fn editor_layout_cases(read: &impl StoreRead, h: memory::v1::MemoryHandle) -> Result<Value> {
    let old = h.inner.get(read)?;
    let mut cases = Vec::new();
    for count in 0..=8 {
        let editors = BoundedVec::new(vec![BoundedBytes::new([9; 29])?; count])?;
        let source = memory::v1::State {
            id: old.id,
            title: old.title.clone(),
            path: old.path.clone(),
            owner: old.owner.clone(),
            editors: editors.clone(),
            version: old.version,
            content: old.content,
            pending: old.pending,
            pending_expected: old.pending_expected,
        };
        let target = memory::v2::State {
            id: old.id,
            title: old.title.clone(),
            path: old.path.clone(),
            owner: old.owner.clone(),
            editors,
            version: old.version,
            content: old.content,
            pending: old.pending,
            pending_expected: old.pending_expected,
            summary: None,
        };
        cases.push(
            json!({"editors":count, "source": encoded_capacity_case(&source)?,
            "target_none": encoded_capacity_case(&target)?}),
        );
        let target_some = memory::v2::State {
            summary: Some(BoundedString::new("s".repeat(256))?),
            ..target
        };
        assert_eq!(
            cdk_rsx_store::codec::object::with_encoded(&target_some, |b| Ok(b.len()))?,
            772 + count * 33,
        );
    }
    Ok(json!(cases))
}

fn encoded_capacity_case<T: Codec>(value: &T) -> Result<Value> {
    let len = cdk_rsx_store::codec::object::with_encoded(value, |b| Ok(b.len()))?;
    let old = len.next_power_of_two().min(T::OBJECT_MAX_SIZE);
    let full =
        cdk_rsx_store::storage::allocation_capacity(len as u64)?.min(T::OBJECT_MAX_SIZE as u64);
    let narrow = full.min(old as u64);
    Ok(json!({"object_bytes":len,"current_reserved":old,
        "current_buddy_bytes":cdk_rsx_store::storage::allocation_capacity(old as u64)?+64,
        "full_class_proposed_reserved":full,"narrow_proposed_reserved":narrow,
        "proposed_buddy_bytes":cdk_rsx_store::storage::allocation_capacity(narrow)?+64}))
}

pub fn verify_v4(read: &impl StoreRead, h: memory::v4::MemoryHandle, blob: Blob) -> Result<()> {
    let value = h.inner.get(read)?;
    assert_eq!(value.content, blob);
    assert_eq!(value.summary_text, None);
    let mut bytes = [0; 1024];
    assert_eq!(value.content.read_range(read, 0, &mut bytes)?, 1024);
    assert_eq!(bytes, [73; 1024]);
    Ok(())
}
