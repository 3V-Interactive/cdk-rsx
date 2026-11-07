use super::*;
impl PageDirectory {
    #[logic(open(super))]
    pub(super) fn valid(self) -> bool {
        pearlite! {
            self.rest@.len() == if self.len@ < INLINE_PAGES@ {0} else {self.len@ - INLINE_PAGES@}
            && forall<i> self.len@ <= i && i < INLINE_PAGES@ ==> self.inline@[i] == Page::EMPTY
        }
    }
    #[logic(open(super))]
    pub(super) fn contents(self) -> Seq<Page> {
        pearlite! { self.inline@.subsequence(0, if self.len@ < INLINE_PAGES@ {self.len@} else {INLINE_PAGES@}).concat(self.rest@) }
    }
}
