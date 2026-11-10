//! Bounded synchronous iterators over an existing database read frame.
//!
//! Mappers run only as the iterator advances and return application values; a
//! borrowed row never becomes an iterator item. Candidate limits apply before
//! caller filter/take combinators. Errors are yielded once and fuse iteration.
//! These are ordinary Rust iterators, not asynchronous streams.
use crate::{
    PrimaryKey, Result,
    backend::{Context, Engine, RowCursor, RowStorage},
    index::{IndexAt, OrderedDefinition, Projection},
    schema::TableSpec,
};
use core::{iter::FusedIterator, marker::PhantomData};

/// The ordered definition selected by a projector's declared position.
pub type IndexDefinition<S, P> =
    <<S as TableSpec>::Indexes as IndexAt<S, <P as Projection<S>>::Position>>::Definition;
/// Query key of the selected ordered definition, including descending wrappers.
pub type IndexKey<S, P> = <IndexDefinition<S, P> as OrderedDefinition<S>>::Key;

fn release_workspace(context: &mut Context<'_>) {
    #[cfg(feature = "minima")]
    drop(context.buffer.take());
    #[cfg(not(feature = "minima"))]
    let _ = context;
}

/// A direct primary cursor mapped lazily into application values.
pub struct Rows<'q, 'resources, R, I: PrimaryKey, C, F> {
    cursor: Option<C>,
    context: &'q mut Context<'resources>,
    map: F,
    remaining: usize,
    marker: PhantomData<fn() -> (R, I)>,
}
impl<'q, 'resources, R, I: PrimaryKey, C: RowCursor<R, I>, F> Rows<'q, 'resources, R, I, C, F> {
    pub(crate) fn new(
        cursor: Option<C>,
        context: &'q mut Context<'resources>,
        limit: usize,
        map: F,
    ) -> Self {
        Self {
            cursor,
            context,
            map,
            remaining: limit,
            marker: PhantomData,
        }
    }
}
impl<R, I, C, F, T> Iterator for Rows<'_, '_, R, I, C, F>
where
    I: PrimaryKey,
    C: RowCursor<R, I>,
    F: FnMut(I, &R) -> Result<T>,
{
    type Item = Result<T>;
    fn next(&mut self) -> Option<Self::Item> {
        if self.remaining == 0 {
            self.cursor = None;
            return None;
        }
        let cursor = self.cursor.as_mut()?;
        self.remaining -= 1;
        let map = &mut self.map;
        let result = cursor.read_next(self.context, |id, row, context| {
            release_workspace(context);
            map(id, row)
        });
        release_workspace(self.context);
        match result {
            Ok(Some(value)) => {
                if self.remaining == 0 {
                    self.cursor = None;
                }
                Some(Ok(value))
            }
            Ok(None) => {
                self.cursor = None;
                self.remaining = 0;
                None
            }
            Err(error) => {
                self.cursor = None;
                self.remaining = 0;
                Some(Err(error))
            }
        }
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        (
            0,
            Some(if self.cursor.is_some() {
                self.remaining
            } else {
                0
            }),
        )
    }
}
impl<R, I, C, F, T> FusedIterator for Rows<'_, '_, R, I, C, F>
where
    I: PrimaryKey,
    C: RowCursor<R, I>,
    F: FnMut(I, &R) -> Result<T>,
{
}

/// A bounded lazy read of ordered `(projected key, primary ID)` entries.
pub struct Entries<C> {
    cursor: Option<C>,
    remaining: usize,
}
impl<C> Entries<C> {
    pub(crate) fn new(cursor: Option<C>, limit: usize) -> Self {
        Self {
            cursor,
            remaining: limit,
        }
    }
}
impl<C: Iterator<Item = Result<T>>, T> Iterator for Entries<C> {
    type Item = Result<T>;
    fn next(&mut self) -> Option<Self::Item> {
        if self.remaining == 0 {
            self.cursor = None;
            return None;
        }
        self.remaining -= 1;
        match self.cursor.as_mut()?.next() {
            Some(Ok(value)) => {
                if self.remaining == 0 {
                    self.cursor = None;
                }
                Some(Ok(value))
            }
            Some(Err(error)) => {
                self.cursor = None;
                self.remaining = 0;
                Some(Err(error))
            }
            None => {
                self.cursor = None;
                self.remaining = 0;
                None
            }
        }
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        (
            0,
            Some(if self.cursor.is_some() {
                self.remaining
            } else {
                0
            }),
        )
    }
}
impl<C: Iterator<Item = Result<T>>, T> FusedIterator for Entries<C> {}

/// Lazy bounded point reads, also used to join secondary IDs to primary rows.
pub struct Lookup<'q, 'resources, R: RowStorage<E>, I: PrimaryKey, E: Engine, C, F> {
    keys: Option<C>,
    rows: &'q R::Rows<I>,
    context: &'q mut Context<'resources>,
    map: F,
    remaining: usize,
    marker: PhantomData<fn() -> E>,
}
impl<'q, 'resources, R: RowStorage<E>, I: PrimaryKey, E: Engine, C, F>
    Lookup<'q, 'resources, R, I, E, C, F>
{
    pub(crate) fn new(
        keys: C,
        rows: &'q R::Rows<I>,
        context: &'q mut Context<'resources>,
        limit: usize,
        map: F,
    ) -> Self {
        Self {
            keys: Some(keys),
            rows,
            context,
            map,
            remaining: limit,
            marker: PhantomData,
        }
    }
}
impl<R, I, E, C, F, T> Iterator for Lookup<'_, '_, R, I, E, C, F>
where
    R: RowStorage<E>,
    I: PrimaryKey,
    E: Engine,
    C: Iterator<Item = Result<I>>,
    F: FnMut(I, Option<&R>) -> Result<T>,
{
    type Item = Result<T>;
    fn next(&mut self) -> Option<Self::Item> {
        if self.remaining == 0 {
            self.keys = None;
            return None;
        }
        let key = match self.keys.as_mut()?.next() {
            Some(Ok(key)) => key,
            Some(Err(error)) => {
                self.keys = None;
                self.remaining = 0;
                return Some(Err(error));
            }
            None => {
                self.keys = None;
                self.remaining = 0;
                return None;
            }
        };
        self.remaining -= 1;
        let map = &mut self.map;
        let result = R::get(self.rows, key, self.context, |row, context| {
            release_workspace(context);
            map(key, row)
        });
        release_workspace(self.context);
        if result.is_err() || self.remaining == 0 {
            self.keys = None;
            self.remaining = 0;
        }
        Some(result)
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        (
            0,
            Some(if self.keys.is_some() {
                self.remaining
            } else {
                0
            }),
        )
    }
}
impl<R, I, E, C, F, T> FusedIterator for Lookup<'_, '_, R, I, E, C, F>
where
    R: RowStorage<E>,
    I: PrimaryKey,
    E: Engine,
    C: Iterator<Item = Result<I>>,
    F: FnMut(I, Option<&R>) -> Result<T>,
{
}
