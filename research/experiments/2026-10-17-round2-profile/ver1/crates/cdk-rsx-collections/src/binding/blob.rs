use super::*;

impl<A: Access> Collection<Blob, A> {
    pub fn len(&self) -> Result<u64> {
        self.scope.read(|read| self.scope.handle().len(read))
    }

    pub fn is_empty(&self) -> Result<bool> {
        self.scope.read(|read| self.scope.handle().is_empty(read))
    }

    pub fn stats(&self) -> Result<BlobStats> {
        self.scope.read(|read| self.scope.handle().stats(read))
    }

    /// Copy up to the buffer length, stopping at EOF. An offset past EOF fails.
    pub fn read_range(&self, offset: u64, out: &mut [u8]) -> Result<usize> {
        self.scope
            .read(|read| self.scope.handle().read_range(read, offset, out))
    }

    /// A position over immutable bytes; construction performs no memory read.
    pub fn cursor(&self) -> BlobCursor<A> {
        BlobCursor {
            cursor: self.scope.handle().cursor(),
            scope: self.scope,
        }
    }
}

/// A scoped position over immutable Blob bytes.
///
/// Reads use the caller's buffer and release their short Store borrow before
/// returning. No whole-blob allocation or per-byte iterator is required. Keep
/// only an owned position across `await`, then open a new scope and cursor.
pub struct BlobCursor<A: Access> {
    cursor: crate::blob::BlobCursor,
    scope: CollectionAccess<Blob, A>,
}

impl<A: Access> BlobCursor<A> {
    pub fn position(&self) -> u64 {
        self.cursor.position()
    }

    /// Set an absolute byte position; EOF is valid, beyond EOF is an error.
    pub fn seek(&mut self, position: u64) -> Result<()> {
        self.scope.read(|read| self.cursor.seek(read, position))
    }

    pub fn read(&mut self, out: &mut [u8]) -> Result<usize> {
        self.scope.read(|read| self.cursor.read(read, out))
    }
}

impl<A: Access> Collection<BlobBuilder, A> {
    pub fn stats(&self) -> Result<BlobStats> {
        self.scope.read(|read| self.scope.handle().stats(read))
    }
}

impl<A: MutAccess> Collection<BlobBuilder, A> {
    pub fn append(&self, bytes: &[u8]) -> Result<()> {
        self.scope
            .write(|write| self.scope.handle().append(write, bytes))
    }

    /// Seal the shared construction identity. All builder aliases then reject
    /// appends; persist the returned Blob handle where the bytes belong.
    pub fn finish(&self) -> Result<Blob> {
        self.scope.write(|write| self.scope.handle().finish(write))
    }
}
