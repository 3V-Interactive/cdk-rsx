use super::*;
#[kani::proof]
#[kani::unwind(8)]
fn actual_owner_reuse_probe() {
    let root = fresh_root(7);
    let old = root.owner().unwrap();
    assert!(root.validate(old).is_ok());
    root.retire_owner(old);
    let new = root.owner().unwrap();
    assert!(new.owner == old.owner && new.generation == old.generation + 1);
    assert!(root.validate(old) == Err(Error::InvalidInput("retired Minima owner")));
    assert!(root.validate(new).is_ok());
    kani::cover!(new.generation == 2, "actual owner retirement and reuse reached");
    root.retire_owner(new);
}
