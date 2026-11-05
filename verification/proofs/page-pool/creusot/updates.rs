//! Checked composition of page ownership and exact run-boundary updates.
use super::*;

#[logic(open(super))]
pub(super) fn table_bit(words: Seq<u64>, table: usize, page: usize) -> bool {
    word_at(words, table, div64(page)) & (1u64 << mod64(page)) != 0u64
}

#[logic(open(super))]
pub(super) fn boundary_consistent(words: Seq<u64>, table: usize, summary: usize) -> bool {
    pearlite! { forall<n: usize> n < BOUNDARY_WORDS ==>
        table_bit(words, summary, n) == (word_at(words, table, n) != 0u64) }
}

#[check(ghost)]
#[ensures(1u8 <= owner as u8 && owner as u8 <= 3u8)]
fn owner_code_range(owner: Owner) {
    match owner {
        Owner::Runtime => {},
        Owner::Store => {},
        Owner::Control => {},
    }
}

#[check(ghost)]
#[bitwise_proof]
#[requires(well_sized(*before) && well_sized(*after))]
#[requires(forall<i> 0 <= i && i < before.len()
    && !(OWNER_OFFSET@ / 8 <= i && i < HEAD_OFFSET@ / 8)
    && !(FREE_OFFSET@ / 8 <= i && i < HEAD_SUMMARY_OFFSET@ / 8)
    ==> after[i] == before[i])]
#[ensures(forall<q: usize> q < MAX_PAGES ==>
    table_bit(*after, HEAD_OFFSET, q) == table_bit(*before, HEAD_OFFSET, q)
    && table_bit(*after, END_OFFSET, q) == table_bit(*before, END_OFFSET, q))]
#[ensures(boundary_consistent(*before, HEAD_OFFSET, HEAD_SUMMARY_OFFSET)
    ==> boundary_consistent(*after, HEAD_OFFSET, HEAD_SUMMARY_OFFSET))]
#[ensures(boundary_consistent(*before, END_OFFSET, END_SUMMARY_OFFSET)
    ==> boundary_consistent(*after, END_OFFSET, END_SUMMARY_OFFSET))]
pub(super) fn owner_update_keeps_boundaries(before: Snapshot<Seq<u64>>, after: Snapshot<Seq<u64>>) {
    proof_assert!(forall<q: usize> q < MAX_PAGES ==> div64(q) < BOUNDARY_WORDS);
    proof_assert!(forall<n: usize> n < BOUNDARY_WORDS ==> div64(n) < BOUNDARY_SUMMARY_WORDS);
    proof_assert!(forall<n: usize> n < BOUNDARY_WORDS ==>
        word_at(*after, HEAD_OFFSET, n) == word_at(*before, HEAD_OFFSET, n)
        && word_at(*after, END_OFFSET, n) == word_at(*before, END_OFFSET, n));
    proof_assert!(forall<n: usize> n < BOUNDARY_SUMMARY_WORDS ==>
        word_at(*after, HEAD_SUMMARY_OFFSET, n) == word_at(*before, HEAD_SUMMARY_OFFSET, n)
        && word_at(*after, END_SUMMARY_OFFSET, n) == word_at(*before, END_SUMMARY_OFFSET, n));
}

#[check(ghost)]
#[bitwise_proof]
#[requires(bit < 64usize)]
#[requires(*after == if *word != 0u64 { *before | (1u64 << bit) }
    else { *before & !(1u64 << bit) })]
#[ensures(forall<q: usize> q < 64usize ==> ((*after & (1u64 << q)) != 0u64) ==
    if q == bit { *word != 0u64 } else { (*before & (1u64 << q)) != 0u64 })]
fn boundary_summary_bits(before: Snapshot<u64>, after: Snapshot<u64>, word: Snapshot<u64>, bit: usize) {}

#[check(ghost)]
#[bitwise_proof]
#[requires(well_sized(*before) && well_sized(*after))]
#[requires((table == HEAD_OFFSET && summary == HEAD_SUMMARY_OFFSET)
    || (table == END_OFFSET && summary == END_SUMMARY_OFFSET))]
#[requires(page < MAX_PAGES)]
#[requires(word_at(*after, table, div64(page)) == if value {
    word_at(*before, table, div64(page)) | (1u64 << mod64(page))
} else { word_at(*before, table, div64(page)) & !(1u64 << mod64(page)) })]
#[requires(word_at(*after, summary, div4096(page)) == if word_at(*after, table, div64(page)) != 0u64 {
    word_at(*before, summary, div4096(page)) | (1u64 << mod64(div64(page)))
} else { word_at(*before, summary, div4096(page)) & !(1u64 << mod64(div64(page))) })]
#[requires(forall<i> 0 <= i && i < before.len()
    && i != table@ / 8 + page@ / 64 && i != summary@ / 8 + page@ / 4096
    ==> after[i] == before[i])]
#[ensures(forall<q: usize> q < MAX_PAGES ==>
    table_bit(*after, HEAD_OFFSET, q) == if table == HEAD_OFFSET && q == page {
        value
    } else { table_bit(*before, HEAD_OFFSET, q) })]
#[ensures(forall<q: usize> q < MAX_PAGES ==>
    table_bit(*after, END_OFFSET, q) == if table == END_OFFSET && q == page {
        value
    } else { table_bit(*before, END_OFFSET, q) })]
#[ensures(forall<q: usize> q < MAX_PAGES ==> owner_bits(*after, q) == owner_bits(*before, q))]
#[ensures(free_consistent(*before) ==> free_consistent(*after))]
#[ensures(boundary_consistent(*before, HEAD_OFFSET, HEAD_SUMMARY_OFFSET)
    ==> boundary_consistent(*after, HEAD_OFFSET, HEAD_SUMMARY_OFFSET))]
#[ensures(boundary_consistent(*before, END_OFFSET, END_SUMMARY_OFFSET)
    ==> boundary_consistent(*after, END_OFFSET, END_SUMMARY_OFFSET))]
pub(super) fn boundary_update_effect(
    before: Snapshot<Seq<u64>>, after: Snapshot<Seq<u64>>,
    table: usize, summary: usize, page: usize, value: bool,
) {
    let before_word = snapshot!(word_at(*before, table, div64(page)));
    let after_word = snapshot!(word_at(*after, table, div64(page)));
    summary_bit_update(before_word, after_word, page % 64, value);
    let before_summary = snapshot!(word_at(*before, summary, div4096(page)));
    let after_summary = snapshot!(word_at(*after, summary, div4096(page)));
    boundary_summary_bits(before_summary, after_summary, after_word, (page / 64) % 64);
    proof_assert!(forall<q: usize> q < MAX_PAGES ==>
        div32(q) < OWNER_WORDS && div64(q) < BOUNDARY_WORDS);
    proof_assert!(forall<n: usize> n < OWNER_WORDS ==> div64(n) < FREE_WORDS);
    proof_assert!(forall<n: usize> n < BOUNDARY_WORDS ==> div64(n) < BOUNDARY_SUMMARY_WORDS);
    proof_assert!(forall<n: usize> n < OWNER_WORDS ==>
        word_at(*after, OWNER_OFFSET, n) == word_at(*before, OWNER_OFFSET, n));
    proof_assert!(forall<n: usize> n < FREE_WORDS ==>
        word_at(*after, FREE_OFFSET, n) == word_at(*before, FREE_OFFSET, n));
    proof_assert!(forall<n: usize> n < BOUNDARY_WORDS && n != div64(page) ==>
        word_at(*after, table, n) == word_at(*before, table, n));
    proof_assert!(forall<n: usize> n < BOUNDARY_SUMMARY_WORDS && n != div4096(page) ==>
        word_at(*after, summary, n) == word_at(*before, summary, n));
}

#[check(ghost)]
#[bitwise_proof]
fn boundary_summaries_reachable() {
    let empty = snapshot!(Seq::create(PAGE_BYTES@ / 8, |_| 0u64));
    proof_assert!(well_sized(*empty));
    proof_assert!(boundary_consistent(*empty, HEAD_OFFSET, HEAD_SUMMARY_OFFSET));
    proof_assert!(boundary_consistent(*empty, END_OFFSET, END_SUMMARY_OFFSET));
}

#[check(ghost)]
#[requires(well_sized(*before) && well_sized(*owned) && well_sized(*headed) && well_sized(*ended))]
#[requires(start < MAX_PAGES && last < MAX_PAGES)]
#[requires(forall<i> 0 <= i && i < before.len()
    && !(OWNER_OFFSET@ / 8 <= i && i < HEAD_OFFSET@ / 8)
    && !(FREE_OFFSET@ / 8 <= i && i < HEAD_SUMMARY_OFFSET@ / 8)
    ==> owned[i] == before[i])]
#[requires(forall<i> 0 <= i && i < owned.len()
    && i != HEAD_OFFSET@ / 8 + start@ / 64 && i != HEAD_SUMMARY_OFFSET@ / 8 + start@ / 4096
    ==> headed[i] == owned[i])]
#[requires(forall<i> 0 <= i && i < headed.len()
    && i != END_OFFSET@ / 8 + last@ / 64 && i != END_SUMMARY_OFFSET@ / 8 + last@ / 4096
    ==> ended[i] == headed[i])]
#[ensures(forall<i> 0 <= i && i < before.len()
    && !(OWNER_OFFSET@ / 8 <= i && i < METADATA_END@ / 8)
    ==> ended[i] == before[i])]
fn mark_table_frame(before: Snapshot<Seq<u64>>, owned: Snapshot<Seq<u64>>,
    headed: Snapshot<Seq<u64>>, ended: Snapshot<Seq<u64>>, start: usize, last: usize) {}

impl<B: Backing + provider::ResourceBacking> Pool<B> {
    #[erasure(Pool::<B>::mark)]
    #[bitwise_proof]
    #[requires(well_sized(control_words(**words)))]
    #[requires(bound(*self, **words))]
    #[requires(0usize < run.count && run.start < MAX_PAGES && run.count <= MAX_PAGES - run.start)]
    #[ensures(well_sized(control_words(^*words)))]
    #[ensures(pool_key(^self) == pool_key(*self))]
    #[ensures(provider::backing_payload((^self).backing) == provider::backing_payload(self.backing))]
    #[ensures(provider::backing_end((^self).backing) == provider::backing_end(self.backing))]
    #[ensures((^*words).ward() == (**words).ward())]
    #[ensures(bound(^self, ^*words))]
    #[ensures(forall<q: usize> q < MAX_PAGES ==> owner_bits(control_words(^*words), q) ==
        if run.start <= q && q < run.start + run.count { owner as u64 }
        else { owner_bits(control_words(**words), q) })]
    #[ensures(forall<q: usize> q < MAX_PAGES ==> table_bit(control_words(^*words), HEAD_OFFSET, q) ==
        if q == run.start { true } else { table_bit(control_words(**words), HEAD_OFFSET, q) })]
    #[ensures(forall<q: usize> q < MAX_PAGES ==> table_bit(control_words(^*words), END_OFFSET, q) ==
        if q == run.start + run.count - 1usize { true } else { table_bit(control_words(**words), END_OFFSET, q) })]
    #[ensures(free_consistent(control_words(**words)) ==> free_consistent(control_words(^*words)))]
    #[ensures(boundary_consistent(control_words(**words), HEAD_OFFSET, HEAD_SUMMARY_OFFSET)
        ==> boundary_consistent(control_words(^*words), HEAD_OFFSET, HEAD_SUMMARY_OFFSET))]
    #[ensures(boundary_consistent(control_words(**words), END_OFFSET, END_SUMMARY_OFFSET)
        ==> boundary_consistent(control_words(^*words), END_OFFSET, END_SUMMARY_OFFSET))]
    #[ensures(forall<i> 0 <= i && i < (control_words(**words)).len()
        && !(OWNER_OFFSET@ / 8 <= i && i < METADATA_END@ / 8)
        ==> (control_words(^*words))[i] == (control_words(**words))[i])]
    #[ensures((^self).config == self.config)]
    pub(super) fn mark_proof(&mut self, owner: Owner, run: Run, mut words: Ghost<&mut Perm<*const [u8]>>) {
        let before = snapshot!(control_words(**words));
        ghost!(owner_code_range(owner));
        self.owners_proof(run, owner as u8, ghost!(&mut **words));
        let owned = snapshot!(control_words(**words));
        ghost!(owner_update_keeps_boundaries(before, owned));
        self.boundary_proof(HEAD_OFFSET, HEAD_SUMMARY_OFFSET, run.start, true, ghost!(&mut **words));
        let headed = snapshot!(control_words(**words));
        ghost!(boundary_update_effect(owned, headed, HEAD_OFFSET, HEAD_SUMMARY_OFFSET, run.start, true));
        self.boundary_proof(
            END_OFFSET,
            END_SUMMARY_OFFSET,
            run.start + run.count - 1,
            true,
            ghost!(&mut **words),
        );
        let ended = snapshot!(control_words(**words));
        ghost!(boundary_update_effect(headed, ended, END_OFFSET, END_SUMMARY_OFFSET,
            run.start + run.count - 1, true));
        ghost!(mark_table_frame(before, owned, headed, ended, run.start, run.start + run.count - 1));
    }
}
