//! Same exclusive image traverses clearing and the source-selected reused-page
//! handoff to Hylix's actual Vec destination. This is a one-page source seam,
//! not the whole generic claim_pages or the retained Rc/RefCell adapter.
use super::*;
use creusot_std::prelude::*;

impl Shared<Image<'_>> {
    #[erasure(Self::reused_linear_source)]
    #[requires(slots@.len() == 2 && *free_head == 1u64)]
    #[requires(0u64 < slots@[0].generation && slots@[0].generation < u64::MAX)]
    #[requires(slots@[0].next_free == 0u64 && slots@[1].next_free == LIVE)]
    #[requires(destination@.len() == 1 && destination@[0].physical == 2u64)]
    #[requires(destination@[0].generation == slots@[1].generation)]
    #[requires(memory.bytes@.len() == 3 * BLOCK_BYTES@)]
    #[ensures(^free_head == 0u64)]
    #[ensures((^slots)@.len() == 2 && (^slots)@[0].generation@ == slots@[0].generation@ + 1)]
    #[ensures((^slots)@[0].next_free == LIVE && (^slots)@[1].generation == slots@[1].generation && (^slots)@[1].next_free == slots@[1].next_free)]
    #[ensures((^destination)@.len() == 2 && (^destination)@[0].physical == destination@[0].physical && (^destination)@[0].generation == destination@[0].generation)]
    #[ensures((^destination)@[1].physical == 1u64 && (^destination)@[1].generation@ == slots@[0].generation@ + 1)]
    #[ensures(^(^memory).bytes == ^memory.bytes)]
    #[ensures((^memory).bytes@.len() == memory.bytes@.len())]
    #[ensures(forall<i> 0 <= i && i < memory.bytes@.len() ==> (^memory).bytes@[i] ==
        if BLOCK_BYTES@ <= i && i < 2 * BLOCK_BYTES@ { 0u8 } else { memory.bytes@[i] })]
    pub fn reused_linear_checked(
        slots: &mut RetainedVec<Slot>, free_head: &mut u64,
        memory: &mut Image<'_>, destination: &mut RetainedVec<Page>,
    ) {
        let page = {
            let physical = *free_head;
            let slot = &mut slots[(physical - 1) as usize];
            let generation = slot.generation + 1;
            let next_free = slot.next_free;
            *slot = Slot { generation, next_free: LIVE, };
            *free_head = next_free;
            Self::clear_checked(memory, physical);
            Page { physical, generation, }
        };
        destination.push(page);
    }
}

/// A reachable owning caller starts dirty, rejoins the original allocation and
/// reads both boundary bytes and arbitrary unchanged header/live-neighbor bytes.
#[requires(index < BLOCK_BYTES as usize)]
pub fn dirty_owner_rejoin(index: usize) {
    let mut bytes = creusot_std::vec![0xa5u8; 3 * BLOCK_BYTES as usize];
    let mut slots = creusot_std::vec![
        Slot { generation: 7, next_free: 0 }, Slot { generation: 9, next_free: LIVE }
    ];
    let mut destination = creusot_std::vec![Page { physical: 2, generation: 9 }];
    let mut free = 1;
    {
        let mut image = Image { bytes: &mut bytes };
        Shared::<Image<'_>>::reused_linear_checked(&mut slots, &mut free, &mut image, &mut destination);
    }
    assert!(bytes[index] == 0xa5u8);
    assert!(bytes[BLOCK_BYTES as usize + index] == 0u8);
    assert!(bytes[2 * BLOCK_BYTES as usize + index] == 0xa5u8);
    assert!(destination.len() == 2 && destination[1].physical == 1u64 && destination[1].generation == 8);
    assert!(destination[0].physical == 2 && destination[0].generation == 9);
}

#[requires(index < 8usize)]
pub fn rejected_write_rejoins_unchanged(index: usize) {
    let mut bytes = creusot_std::vec![0x71u8; 8];
    {
        let mut image = Image { bytes: &mut bytes };
        let result = image.write_checked(7, &[1u8, 2u8]);
        assert!(result.is_err());
    }
    assert!(bytes[index] == 0x71u8);
}

/// Nonuniform input distinguishes source origin from a repeated first byte.
pub fn nonuniform_copy_origin() {
    let mut bytes = creusot_std::vec![0x71u8; 8];
    {
        let mut image = Image { bytes: &mut bytes };
        let result = image.write_checked(2, &[13u8, 29u8, 71u8]);
        assert!(result.is_ok());
    }
    assert!(bytes[2] == 13u8 && bytes[3] == 29u8);
    assert!(bytes[4] == 71u8);
    assert!(bytes[1] == 0x71u8 && bytes[5] == 0x71u8);
}
