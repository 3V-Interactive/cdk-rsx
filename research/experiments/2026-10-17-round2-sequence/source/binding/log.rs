use super::*;

pub type AppendLogIter<T, A> = sequence::SequenceIter<T, A, AppendLog<T>>;

impl<T: Codec, A: Access> SequenceView<AppendLog<T>, A> {
    pub fn len(&self) -> Result<u64> {
        self.scope.read(|read| self.scope.handle().len(read))
    }

    pub fn is_empty(&self) -> Result<bool> {
        self.scope.read(|read| self.scope.handle().is_empty(read))
    }

    pub fn get(&self, position: u64) -> Result<Option<T>> {
        self.get_indexed(
            self.scope.handle().id(),
            crate::sequence::LOG_KIND,
            position,
        )
    }

    pub fn first_position(&self) -> Result<u64> {
        self.scope
            .read(|read| self.scope.handle().first_position(read))
    }

    pub fn next_position(&self) -> Result<u64> {
        self.scope
            .read(|read| self.scope.handle().next_position(read))
    }

    /// Seek once and return a bounded page with absolute continuation positions.
    /// The limit must be 1..=256. Pruned and out-of-range positions fail; unlike
    /// HistoryRing this operation does not clamp them to the retained interval.
    pub fn read_page(&self, from: u64, limit: usize) -> Result<LogPage<T>> {
        self.scope
            .read(|read| self.scope.handle().read_page(read, from, limit))
    }

    /// Iterate the retained log with one index seek and linked-chunk traversal.
    /// Unlike absolute-position pages, this transient iterator is invalidated
    /// by any append or prune on the same log. It never crosses `await`.
    pub fn iter(&self) -> Result<AppendLogIter<T, A>> {
        let cursor = self.scope.read(|read| self.scope.handle().cursor(read))?;
        Ok(sequence::SequenceIter::new(cursor, self.scope))
    }

    /// Start at an absolute retained position, permitting the end. A pruned or
    /// not-yet-appended position returns `Bounds` instead of being clamped.
    pub fn iter_from(&self, from: u64) -> Result<AppendLogIter<T, A>> {
        let cursor = self
            .scope
            .read(|read| self.scope.handle().cursor_from(read, from))?;
        Ok(sequence::SequenceIter::new(cursor, self.scope))
    }
}

impl<T: Codec, A: MutAccess> SequenceView<AppendLog<T>, A> {
    pub fn append(&self, value: T) -> Result<u64> {
        self.scope
            .write(|write| self.scope.handle().append(write, value))
    }

    /// Remove at most `limit` entries before an absolute position. Resume with
    /// the same boundary while the returned progress has `done == false`.
    pub fn prune_before(&self, before: u64, limit: usize) -> Result<PruneProgress> {
        self.scope
            .write(|write| self.scope.handle().prune_before(write, before, limit))
    }
}
