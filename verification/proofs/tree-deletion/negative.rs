#[cfg_attr(kani,kani::proof)]
#[cfg_attr(kani,kani::unwind(1024))]
fn opening_does_not_preserve_old_slot_one() {
    let mut changed=node::<3,0>(15,false); let before=changed.clone();
    Map::<W<3>,W<0>>::open_entry(&mut changed,0);
    assert!((key::<3,0>(&changed,1)==key::<3,0>(&before,1)),"NEGATIVE_OPEN_SKIPS_KEY_SHIFT");
}
fn main() {}
