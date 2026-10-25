use super::*;

impl<T: Codec, A: Access> Collection<NodeStore<T>, A> {
    pub fn len(&self) -> Result<u64> {
        self.scope.read(|r| self.scope.handle().len(r))
    }
    pub fn is_empty(&self) -> Result<bool> {
        self.scope.read(|r| self.scope.handle().is_empty(r))
    }
    pub fn contains(&self, id: NodeId<T>) -> Result<bool> {
        self.scope.read(|r| self.scope.handle().contains(r, id))
    }
    pub fn get(&self, id: NodeId<T>) -> Result<Option<T>> {
        self.scope.read(|r| self.scope.handle().get(r, id))
    }
    pub fn scan(&self, after: Option<NodeId<T>>, limit: usize) -> Result<Vec<(NodeId<T>, T)>> {
        self.scope
            .read(|r| self.scope.handle().scan(r, after, limit))
    }
}

impl<T: Codec, A: MutAccess> Collection<NodeStore<T>, A> {
    pub fn insert(&self, value: T) -> Result<NodeId<T>> {
        self.scope.write(|w| self.scope.handle().insert(w, value))
    }
    pub fn edit<O>(&self, id: NodeId<T>, edit: impl FnOnce(&mut T) -> Result<O>) -> Result<O> {
        self.scope.write(|w| self.scope.handle().edit(w, id, edit))
    }
    pub fn remove(&self, id: NodeId<T>) -> Result<bool> {
        self.scope.write(|w| self.scope.handle().remove(w, id))
    }
}

/// Ordered node traversal. IDs survive value edits and removals, but this live
/// iterator rejects mutations of its collection. An error is yielded only once.
pub struct NodeIter<T: Codec, A: Access> {
    cursor: crate::nodes::NodeCursor<T>,
    scope: CollectionAccess<NodeStore<T>, A>,
    done: bool,
}
pub struct NodeIds<T: Codec, A: Access> {
    cursor: NodeIter<T, A>,
}
impl<T: Codec, A: Access> Collection<NodeStore<T>, A> {
    pub fn iter(&self) -> Result<NodeIter<T, A>> {
        self.iter_from(None)
    }
    /// Resume strictly after `after`; removed IDs remain valid continuations.
    pub fn iter_from(&self, after: Option<NodeId<T>>) -> Result<NodeIter<T, A>> {
        let cursor = self
            .scope
            .read(|r| self.scope.handle().cursor_from(r, after))?;
        Ok(NodeIter {
            cursor,
            scope: self.scope,
            done: false,
        })
    }
    pub fn ids(&self) -> Result<NodeIds<T, A>> {
        Ok(self.iter()?.ids())
    }
}
impl<T: Codec, A: Access> NodeIter<T, A> {
    pub fn try_next(&mut self) -> Result<Option<(NodeId<T>, T)>> {
        if self.done {
            return Ok(None);
        }
        let result = if let Some(scope) = self.scope.immutable_scope() {
            scope.read(|r| self.cursor.next_admitted(r))
        } else {
            self.scope.read(|r| self.cursor.next(r))
        };
        if !matches!(&result, Ok(Some(_))) {
            self.done = true;
        }
        result
    }
    pub fn try_next_id(&mut self) -> Result<Option<NodeId<T>>> {
        if self.done {
            return Ok(None);
        }
        let result = if let Some(scope) = self.scope.immutable_scope() {
            scope.read(|r| self.cursor.next_id_admitted(r))
        } else {
            self.scope.read(|r| self.cursor.next_id(r))
        };
        if !matches!(&result, Ok(Some(_))) {
            self.done = true;
        }
        result
    }
    pub fn ids(self) -> NodeIds<T, A> {
        NodeIds { cursor: self }
    }
}
impl<T: Codec, A: Access> Iterator for NodeIter<T, A> {
    type Item = Result<(NodeId<T>, T)>;
    fn next(&mut self) -> Option<Self::Item> {
        self.try_next().transpose()
    }
}
impl<T: Codec, A: Access> FusedIterator for NodeIter<T, A> {}
impl<T: Codec, A: Access> NodeIds<T, A> {
    pub fn try_next(&mut self) -> Result<Option<NodeId<T>>> {
        self.cursor.try_next_id()
    }
}
impl<T: Codec, A: Access> Iterator for NodeIds<T, A> {
    type Item = Result<NodeId<T>>;
    fn next(&mut self) -> Option<Self::Item> {
        self.try_next().transpose()
    }
}
impl<T: Codec, A: Access> FusedIterator for NodeIds<T, A> {}
