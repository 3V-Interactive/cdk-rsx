//! Resource-coupled counter component. Full forest/bin/history composition is
//! separate: no numeric count creates a payload permission.
use super::*;
use core::mem::MaybeUninit;
use creusot_std::{ghost::Perm, invariant::Guarded, logic::{FMap, Seq}, prelude::*};

type Cell<'a> = Guarded<&'a mut Perm<*const [MaybeUninit<u8>]>, *const [MaybeUninit<u8>]>;
type Identity = (*const MaybeUninit<u8>, usize);
struct Pool<'a> { free: FMap<usize, Cell<'a>>, issued: FMap<usize, Identity> }
struct Ticket<'a> { key: usize, cell: Cell<'a> }

#[logic(open(self))]
fn identity(cell: Cell) -> Identity {
    pearlite! { (cell.guard().thin(), cell.guard().len_logic()) }
}

#[logic(open(self))]
fn valid(pool: Pool) -> bool {
    pearlite! { (forall<key> !pool.free.contains(key) || !pool.issued.contains(key))
        && (forall<key> pool.free.contains(key) ==> 256 <= pool.free[key].inner.val_unsized()@.len()) }
}
#[logic(open(self))]
fn issued_matches(pool: Pool, ticket: Ticket) -> bool {
    pearlite! { pool.issued.get(ticket.key) == Some(identity(ticket.cell)) }
}
#[logic(open(self))]
fn counter_frame(before: PageHeader, after: PageHeader) -> bool {
    pearlite! { before.previous == after.previous && before.next == after.next
        && before.free == after.free && before.available == after.available
        && before.nonempty_words == after.nonempty_words && before.band == after.band }
}

#[check(ghost)]
#[requires(valid(*pool) && pool.free.contains(*key) && !pool.issued.contains(*key))]
#[ensures(valid(^pool))]
#[ensures(issued_matches(^pool, result))]
#[ensures(result.key == *key && result.cell == pool.free[*key])]
#[ensures(256 <= result.cell.inner.val_unsized()@.len())]
#[ensures((^pool).free == pool.free.remove(*key))]
#[ensures((^pool).issued == pool.issued.insert(*key, identity(result.cell)))]
#[ensures((^pool).issued.len() == pool.issued.len() + 1)]
fn issue<'a>(pool: &mut Pool<'a>, key: Ghost<usize>) -> Ticket<'a> {
    let key = key.into_inner();
    let cell = pool.free.remove_ghost(&key).unwrap();
    let ward = snapshot!(identity(cell));
    pool.issued.insert_ghost(key, ward.into_ghost().into_inner());
    Ticket { key, cell }
}

#[check(ghost)]
#[requires(valid(*pool) && issued_matches(*pool, ticket) && 256 <= ticket.cell.inner.val_unsized()@.len())]
#[ensures(valid(^pool))]
#[ensures((^pool).free == pool.free.insert(ticket.key, ticket.cell))]
#[ensures((^pool).issued == pool.issued.remove(ticket.key))]
#[ensures((^pool).issued.len() + 1 == pool.issued.len())]
#[ensures(pool.issued.len() == 1 ==> (^pool).issued.is_empty())]
fn give_back<'a>(pool: &mut Pool<'a>, ticket: Ticket<'a>) {
    pool.issued.remove_ghost(&ticket.key).unwrap();
    pool.free.insert_ghost(ticket.key, ticket.cell);
}

#[erasure(super::issue_counter)]
#[requires(*(**header).ward() == page as *const PageHeader)]
#[requires((**header).val().live_spans@ == (**pool).issued.len())]
#[requires((**pool).issued.len() < u16::MAX@)]
#[requires(valid(**pool) && (**pool).free.contains(*key) && !(**pool).issued.contains(*key))]
#[ensures((^*header).ward() == (**header).ward())]
#[ensures(counter_frame((**header).val(), (^*header).val()))]
#[ensures((^*header).val().live_spans@ == (^*pool).issued.len())]
#[ensures((^*header).val().live_spans@ == (**header).val().live_spans@ + 1)]
#[ensures(valid(^*pool) && issued_matches(^*pool, *result))]
#[ensures(result.key == *key && result.cell == (**pool).free[*key])]
#[ensures(256 <= result.cell.inner.val_unsized()@.len())]
#[ensures((^*pool).free == (**pool).free.remove(*key))]
#[ensures((^*pool).issued == (**pool).issued.insert(*key, identity(result.cell)))]
unsafe fn issue_counter_checked<'a>(page: *mut PageHeader,
    mut header: Ghost<&mut Perm<*const PageHeader>>, mut pool: Ghost<&mut Pool<'a>>, key: Ghost<usize>) -> Ghost<Ticket<'a>> {
    let ticket = ghost! { issue(&mut **pool, key) };
    unsafe { (*Perm::as_mut(page, ghost!(&mut **header))).live_spans += 1; }
    ticket
}

#[erasure(super::return_counter)]
#[requires(*(**header).ward() == page as *const PageHeader)]
#[requires((**header).val().live_spans@ == (**pool).issued.len())]
#[requires(valid(**pool) && issued_matches(**pool, *ticket) && 256 <= ticket.cell.inner.val_unsized()@.len())]
#[ensures((^*header).ward() == (**header).ward())]
#[ensures(counter_frame((**header).val(), (^*header).val()))]
#[ensures((^*header).val().live_spans@ == (^*pool).issued.len())]
#[ensures((^*header).val().live_spans@ + 1 == (**header).val().live_spans@)]
#[ensures(valid(^*pool))]
#[ensures((^*pool).free == (**pool).free.insert(ticket.key, ticket.cell))]
#[ensures((^*pool).issued == (**pool).issued.remove(ticket.key))]
#[ensures((**header).val().live_spans == 1u16 ==> (^*pool).issued.is_empty())]
unsafe fn return_counter_checked<'a>(page: *mut PageHeader,
    mut header: Ghost<&mut Perm<*const PageHeader>>, mut pool: Ghost<&mut Pool<'a>>, ticket: Ghost<Ticket<'a>>) {
    unsafe { (*Perm::as_mut(page, ghost!(&mut **header))).live_spans -= 1; }
    ghost! { give_back(&mut **pool, ticket.into_inner()); };
}

// A real owning image supplies the capabilities. Counter-only source selection
// does not claim its free bitmap describes these payload cells as live spans.
fn owning_ledger(mut header: PageHeader, image: &mut [MaybeUninit<u8>]) {
    if image.len() < 512 { return; }
    header.live_spans = 0;
    let before = snapshot!(image@);
    let (page, mut header_permission) = Perm::from_mut(&mut header);
    let (_pointer, mut payload_permission) = Perm::from_mut(image);
    let cut = snapshot!(256);
    let (first, mut rest) = ghost! { payload_permission.inner.split_at_mut(cut.into_ghost().into_inner()) }.split();
    let cut = snapshot!(256);
    let (second, trailing) = ghost! { rest.inner.split_at_mut(cut.into_ghost().into_inner()) }.split();
    let mut pool = ghost! { Pool { free: FMap::new().into_inner(), issued: FMap::new().into_inner() } };
    ghost! {
        pool.free.insert_ghost(2, first.into_inner());
        pool.free.insert_ghost(3, second.into_inner());
    };
    ghost_let!(mut header_token = &mut *header_permission.inner);
    let first_ticket = unsafe { issue_counter_checked(page, ghost!(&mut **header_token), ghost!(&mut *pool), ghost!(2usize)) };
    let second_ticket = unsafe { issue_counter_checked(page, ghost!(&mut **header_token), ghost!(&mut *pool), ghost!(3usize)) };
    proof_assert!((**header_token).val().live_spans == 2u16);
    unsafe { return_counter_checked(page, ghost!(&mut **header_token), ghost!(&mut *pool), first_ticket); }
    proof_assert!((**header_token).val().live_spans == 1u16 && pool.issued.contains(3usize));
    unsafe { return_counter_checked(page, ghost!(&mut **header_token), ghost!(&mut *pool), second_ticket); }
    proof_assert!((**header_token).val().live_spans == 0u16 && pool.issued.is_empty());
    proof_assert!(pool.free.len() == 2);
    drop(pool);
    drop(trailing);
    drop(rest);
    drop(payload_permission);
    drop(header_token);
    drop(header_permission);
    proof_assert!(image@ == *before);
    proof_assert!(header.live_spans == 0u16);
}

fn owning_witness() {
    let header = PageHeader { previous: core::ptr::null_mut(), next: core::ptr::null_mut(),
        free: [0; TREE_WORDS], live_spans: 0, available: 0, nonempty_words: 0, band: 0 };
    let mut image = [MaybeUninit::uninit(); 65024];
    image[0] = MaybeUninit::new(0x51u8);
    image[256] = MaybeUninit::new(0xa5u8);
    owning_ledger(header, &mut image);
    proof_assert!(image[0]@ == Some(0x51u8));
    proof_assert!(image[256]@ == Some(0xa5u8));
    proof_assert!(image[1]@ == None && image[257]@ == None && image[65023]@ == None);
}
