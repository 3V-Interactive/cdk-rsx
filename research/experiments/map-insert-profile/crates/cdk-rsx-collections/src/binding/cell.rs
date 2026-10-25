use super::*;

impl<T: Codec, A: Access> Collection<Cell<T>, A> {
    pub fn get(&self) -> Result<T> {
        self.scope.read(|read| self.scope.handle().get(read))
    }
}

impl<T: Codec, A: MutAccess> Collection<Cell<T>, A> {
    pub fn set(&self, value: T) -> Result<()> {
        self.scope
            .write(|write| self.scope.handle().set(write, value))
    }
    /// Replace the value and return its previous snapshot.
    pub fn replace(&self, value: T) -> Result<T> {
        self.scope
            .write(|write| self.scope.handle().replace(write, value))
    }
    /// The callback holds the scoped writer; do not call bound services inside it.
    pub fn edit<TOut>(&self, edit: impl FnOnce(&mut T) -> Result<TOut>) -> Result<TOut> {
        self.scope
            .write(|write| self.scope.handle().edit(write, edit))
    }
}
