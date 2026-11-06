use creusot_std::prelude::*;

/// A checked owning entry caller composes both complete source ranges before
/// constructing the scheduler workspace or invoking the byte transfer.
#[ensures(^(^memory).bytes == ^memory.bytes)]
#[ensures((^memory).bytes@.len() == memory.bytes@.len())]
#[ensures((result == Ok(())) == (source@ + len@ <= memory.bytes@.len() && target@ + len@ <= memory.bytes@.len()))]
#[ensures(forall<i> 0 <= i && i < memory.bytes@.len() ==> (^memory).bytes@[i] ==
    if result == Ok(()) && target@ <= i && i < target@ + len@ { memory.bytes@[source@ + i - target@] }
    else { memory.bytes@[i] })]
pub fn admitted_copy(memory: &mut Image<'_>, source: u64, target: u64, len: usize) -> Result<()> {
    memory.bounds_checked(source, len)?;
    memory.bounds_checked(target, len)?;
    checked(source, target, len as u64, target > source && target - source < len as u64, memory)
}

pub fn owner_backward() {
    let mut bytes = creusot_std::vec![5u8; 8192];
    bytes[0] = 13; bytes[4080] = 29; bytes[4092] = 71; bytes[7000] = 17;
    {
        let mut image = Image { bytes: &mut bytes };
        let copied = admitted_copy(&mut image, 0, 1, 4093);
        assert!(copied.is_ok());
    }
    assert!(bytes[1] == 13 && bytes[4081] == 29 && bytes[4093] == 71);
    assert!(bytes[0] == 13 && bytes[7000] == 17);
}

pub fn owner_forward() {
    let mut bytes = creusot_std::vec![5u8; 8192];
    bytes[1] = 13; bytes[4081] = 29; bytes[4093] = 71; bytes[7000] = 17;
    {
        let mut image = Image { bytes: &mut bytes };
        let copied = admitted_copy(&mut image, 1, 0, 4093);
        assert!(copied.is_ok());
    }
    assert!(bytes[0] == 13 && bytes[4080] == 29 && bytes[4092] == 71);
    assert!(bytes[4093] == 71 && bytes[7000] == 17);
}

pub fn owner_empty_and_rejected() {
    let mut bytes = creusot_std::vec![17u8; 16];
    bytes[0] = 13; bytes[15] = 29;
    {
        let mut image = Image { bytes: &mut bytes };
        let empty = admitted_copy(&mut image, 16, 0, 0);
        assert!(empty.is_ok());
        let empty = admitted_copy(&mut image, 0, 16, 0);
        assert!(empty.is_ok());
        let rejected = admitted_copy(&mut image, 15, 0, 2);
        assert!(rejected.is_err());
        let overflow = admitted_copy(&mut image, u64::MAX, 0, 2);
        assert!(overflow.is_err());
        let target = admitted_copy(&mut image, 0, 15, 2);
        assert!(target.is_err());
    }
    assert!(bytes[0] == 13 && bytes[1] == 17 && bytes[15] == 29);
}
