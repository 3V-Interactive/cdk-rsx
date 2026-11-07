use super::*;
// Same complete Copy array-repeat expression as PageDirectory::new. Kept in a
// separately checked helper because the erasure frontend rejects Repeat nodes.
#[ensures(result@.len() == INLINE_PAGES@)]
#[ensures(forall<i> 0 <= i && i < INLINE_PAGES@ ==> result@[i] == Page::EMPTY)]
pub(super) fn empty_inline() -> [Page; INLINE_PAGES] {
    [Page::EMPTY; INLINE_PAGES]
}
