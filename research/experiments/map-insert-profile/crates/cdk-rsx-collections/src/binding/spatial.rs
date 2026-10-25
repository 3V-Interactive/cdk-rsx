use super::*;

impl<A: Access> Collection<RTree, A>
where
    A::Reader: Sized,
{
    pub fn search_page(
        &self,
        area: Rect,
        limit: usize,
        budget: usize,
        cursor: Option<SearchCursor>,
    ) -> Result<SearchPage> {
        self.scope.read(|r| {
            self.scope
                .handle()
                .search_page(r, area, limit, budget, cursor)
        })
    }
}

impl<A: Access> Collection<RTree, A>
where
    A::Reader: Sized,
{
    pub fn is_empty(&self) -> Result<bool> {
        self.scope.read(|r| self.scope.handle().is_empty(r))
    }
    pub fn len(&self) -> Result<u64> {
        self.scope.read(|r| self.scope.handle().len(r))
    }
}

impl<A: MutAccess> Collection<RTree, A>
where
    A::Writer: Sized,
{
    pub fn insert(&self, area: Rect, value: u64) -> Result<()> {
        self.scope
            .write(|w| self.scope.handle().insert(w, area, value))
    }
    /// Budget exhaustion traps the execution; retry with a larger bound.
    pub fn remove_with_budget(&self, area: Rect, value: u64, budget: usize) -> Result<bool> {
        self.scope.write(|w| {
            self.scope
                .handle()
                .remove_with_budget(w, area, value, budget)
        })
    }
    pub fn remove(&self, area: Rect, value: u64) -> Result<bool> {
        self.scope
            .write(|w| self.scope.handle().remove(w, area, value))
    }
}
