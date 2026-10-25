use cdk_rsx_store::codec::{ContractId, object, to_bytes};
use cdk_rsx_store::collections::{
    blob::{Blob, BlobBuilder},
    cell::Cell,
    map::{Map, Set},
    nodes::{NodeId, NodeStore},
    spatial::{RTree, Rect},
};
use cdk_rsx_store::{Codec, OwnerId, Result, Store, VecMemory};

const OWNER: OwnerId = OwnerId(917);

fn check_handle<T: Codec>(value: &T, width: usize, reference_count: usize) -> Result<()> {
    assert_eq!(T::FIXED_SIZE, Some(width));
    assert_eq!(T::OBJECT_SIZE, Some(width));
    assert_eq!(T::OBJECT_ALIGN, 8);
    let wire = to_bytes(value)?;
    let mut fixed = vec![0xa5; width];
    value.encode_fixed(&mut fixed)?;
    assert_eq!(wire, fixed);
    let mut object = vec![0xa5; width];
    value.encode_object(&mut object)?;
    assert_eq!(wire, object);
    assert_eq!(to_bytes(&T::decode_object(&object)?)?, wire);
    assert!(value.encode_fixed(&mut object[..width - 1]).is_err());
    assert!(value.encode_object(&mut object[..width - 1]).is_err());
    assert!(T::decode_object(&object[..width - 1]).is_err());
    object.push(0);
    assert!(T::decode_object(&object).is_err());

    let mut references = Vec::new();
    value.visit_references(&mut |id| references.push(id));
    assert_eq!(references.len(), reference_count);
    let decoded = T::decode_object(&fixed)?;
    let mut decoded_references = Vec::new();
    decoded.visit_references(&mut |id| decoded_references.push(id));
    assert_eq!(references, decoded_references);
    Ok(())
}

#[test]
fn collection_handles_preserve_bytes_and_retaining_edges() -> Result<()> {
    let mut store = Store::format(VecMemory::new())?;
    store.write(OWNER, |tx| {
        check_handle(&Map::<u64, u64>::new(tx)?, 32, 1)?;
        check_handle(&Set::<u64>::new(tx)?, 32, 1)?;
        check_handle(&Blob::new(tx, b"object ABI")?, 32, 1)?;
        check_handle(&BlobBuilder::create(tx, 64)?, 32, 1)?;
        check_handle(&RTree::create(tx)?, 32, 1)?;
        let nodes = NodeStore::<u64>::new(tx)?;
        check_handle(&nodes, 64, 2)?;
        let id = nodes.insert(tx, 77)?;
        check_handle(&id, 40, 0)?;
        Ok(())
    })
}

#[test]
fn fixed_rectangle_rejects_invalid_bounds_and_wrong_lengths() -> Result<()> {
    let rect = Rect::new(-5, -3, 7, 11)?;
    check_handle(&rect, 32, 0)?;
    let mut bytes = [0; 32];
    rect.encode_object(&mut bytes)?;
    assert_eq!(&bytes[..8], &(-5i64).to_le_bytes());
    bytes[..8].copy_from_slice(&8i64.to_le_bytes());
    assert!(Rect::decode_object(&bytes).is_err());
    Ok(())
}

// These types have the same ordinary wire contract but different object ABIs.
// A collection must propagate the representation that it actually stores.
struct ObjectRevision<const REVISION: u64>(u64);
impl<const REVISION: u64> Codec for ObjectRevision<REVISION> {
    const SCHEMA: u64 = 0x6f62_6a65_6374_0001;
    const MAX_SIZE: usize = 8;
    const FIXED_SIZE: Option<usize> = Some(8);
    const OBJECT_ALIGN: usize = 8;
    const REFERENCE_DEPTH: Option<u32> = Some(0);
    const OBJECT_CONTRACT: ContractId = object::hash(
        "test-object-revision",
        Self::OBJECT_SIZE,
        Self::OBJECT_ALIGN,
    )
    .u64(REVISION)
    .finish();

    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        self.0.encode(out)
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        Ok(Self(u64::decode(bytes)?))
    }
    fn encode_fixed(&self, out: &mut [u8]) -> Result<()> {
        self.0.encode_fixed(out)
    }
}

#[test]
fn maps_and_node_stores_identify_wire_payloads_not_unused_object_layouts() {
    assert_eq!(ObjectRevision::<1>::CONTRACT, ObjectRevision::<2>::CONTRACT);
    assert_ne!(
        ObjectRevision::<1>::OBJECT_CONTRACT,
        ObjectRevision::<2>::OBJECT_CONTRACT
    );
    assert_eq!(
        Map::<u64, ObjectRevision<1>>::OBJECT_CONTRACT,
        Map::<u64, ObjectRevision<2>>::OBJECT_CONTRACT,
    );
    assert_eq!(
        NodeStore::<ObjectRevision<1>>::OBJECT_CONTRACT,
        NodeStore::<ObjectRevision<2>>::OBJECT_CONTRACT,
    );
    assert_eq!(Set::<u64>::OBJECT_CONTRACT, Map::<u64, ()>::OBJECT_CONTRACT);
}

#[test]
fn nested_cell_object_changes_propagate_through_wire_map_handles() {
    assert_ne!(
        Map::<u64, Cell<ObjectRevision<1>>>::OBJECT_CONTRACT,
        Map::<u64, Cell<ObjectRevision<2>>>::OBJECT_CONTRACT,
    );
    assert_ne!(
        NodeStore::<Cell<ObjectRevision<1>>>::OBJECT_CONTRACT,
        NodeStore::<Cell<ObjectRevision<2>>>::OBJECT_CONTRACT,
    );
}

#[test]
#[cfg(feature = "derive")]
fn root_object_contract_observes_indirect_collection_payload_changes() {
    #[derive(cdk_rsx_store::Persistent)]
    struct First {
        records: Map<u64, Cell<ObjectRevision<1>>>,
    }
    #[derive(cdk_rsx_store::Persistent)]
    struct Second {
        records: Map<u64, Cell<ObjectRevision<2>>>,
    }
    assert_eq!(First::OBJECT_SIZE, Some(32));
    assert_eq!(Second::OBJECT_SIZE, Some(32));
    assert_ne!(First::OBJECT_CONTRACT, Second::OBJECT_CONTRACT);
}

#[test]
fn logical_node_addresses_remain_nonrecursive() {
    assert_eq!(
        NodeId::<ObjectRevision<1>>::OBJECT_CONTRACT,
        NodeId::<ObjectRevision<2>>::OBJECT_CONTRACT,
    );
    assert_eq!(NodeId::<ObjectRevision<1>>::REFERENCE_DEPTH, Some(0));
}
