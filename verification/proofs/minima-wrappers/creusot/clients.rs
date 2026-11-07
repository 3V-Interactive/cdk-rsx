use super::*;

pub fn inline_and_spill_witness() {
    let mut directory = PageDirectory::new();
    let mut count = 0usize;
    #[invariant(directory.valid())]
    #[invariant(directory.len == count && count <= 17usize)]
    #[invariant(forall<i> 0 <= i && i < count@ ==> directory.contents()[i].physical@ == i+1 && directory.contents()[i].generation == 1u64)]
    while count < 17 {
        directory.push(Page {physical:count as u64+1,generation:1});
        count += 1;
    }
    let first = directory.get(0).unwrap();
    assert!(first.physical == 1);
    let spill = directory.get(16).unwrap();
    assert!(spill.physical == 17);
    directory.truncate(3);
    assert!(directory.get(3).is_none());
    assert!(directory.get(2).unwrap().physical == 3);
    directory.truncate(0);
    assert!(directory.get(0).is_none());
}
