//! Direct SDK carriers. No Ashroot storage adapter or planner is used here.
#[cfg(feature = "hylix")]
use crate::model::Encoded;
use crate::model::{Id, Row};
use ashroot::{Error, Key, Result};
use core::ops::Bound;

#[derive(Clone, Default)]
pub struct Resources {
    #[cfg(feature = "minima")]
    inner: Option<MinimaResources>,
}
#[cfg(feature = "minima")]
#[derive(Clone)]
struct MinimaResources {
    root: cdk_rsx_engine_minima::Root,
    storage: std::rc::Rc<std::cell::RefCell<dyn cdk_rsx_engine_minima::Storage>>,
    buffer: std::rc::Rc<std::cell::RefCell<cdk_rsx_engine_minima::NodeBuffer>>,
}
impl Resources {
    #[cfg(feature = "minima")]
    pub fn minima<T: cdk_rsx_engine_minima::Storage + 'static>(
        root: cdk_rsx_engine_minima::Root,
        storage: std::rc::Rc<std::cell::RefCell<T>>,
    ) -> Result<Self> {
        if !storage
            .try_borrow()
            .map_err(|_| Error::Resource)?
            .same_root(&root)
        {
            return Err(Error::Resource);
        }
        Ok(Self {
            inner: Some(MinimaResources {
                root,
                storage,
                buffer: std::rc::Rc::new(std::cell::RefCell::new(
                    cdk_rsx_engine_minima::NodeBuffer::new(),
                )),
            }),
        })
    }
    #[cfg(feature = "minima")]
    pub fn root(&self) -> Result<cdk_rsx_engine_minima::Root> {
        Ok(self.inner.as_ref().ok_or(Error::Resource)?.root.clone())
    }
    #[cfg(feature = "minima")]
    fn with<T>(
        &self,
        run: impl FnOnce(
            &mut dyn cdk_rsx_engine_minima::Storage,
            &mut cdk_rsx_engine_minima::Workspace<'_>,
        ) -> Result<T>,
    ) -> Result<T> {
        let resources = self.inner.as_ref().ok_or(Error::Resource)?;
        let mut storage = resources
            .storage
            .try_borrow_mut()
            .map_err(|_| Error::Resource)?;
        if !storage.same_root(&resources.root) {
            return Err(Error::Resource);
        }
        let mut buffer = resources
            .buffer
            .try_borrow_mut()
            .map_err(|_| Error::Resource)?;
        run(&mut *storage, &mut buffer.workspace())
    }
}

#[cfg(not(any(feature = "hylix", feature = "minima")))]
pub type Rows<R> = cdk_rsx_collections::nyxus::Map<Id, R>;
#[cfg(feature = "hylix")]
pub type Rows<R> = cdk_rsx_collections::hylix::Map<Encoded<Id>, R>;
#[cfg(feature = "minima")]
pub struct Rows<R: cdk_rsx_engine_minima::Fixed> {
    slots: cdk_rsx_collections_minima::SlotArena<R>,
    directory: cdk_rsx_collections::nyxus::Map<Id, (u64, u64)>,
}
#[cfg(feature = "minima")]
unsafe impl<R: cdk_rsx_engine_minima::Fixed> cdk_rsx_engine_nyxus::NyxusData for Rows<R> {
    const __NYXUS_POLICY: [u8; 32] = cdk_rsx_engine_minima::MINIMA_POLICY;
}

#[cfg(not(feature = "hylix"))]
pub type Index<K> = cdk_rsx_collections::nyxus::Set<(K, Id)>;
#[cfg(feature = "hylix")]
pub type Index<K> = cdk_rsx_collections::hylix::Set<Encoded<(K, Id)>>;
#[cfg(not(feature = "hylix"))]
pub type Unique<K> = cdk_rsx_collections::nyxus::Map<K, Id>;
#[cfg(feature = "hylix")]
pub type Unique<K> = cdk_rsx_collections::hylix::Map<Encoded<K>, Encoded<Id>>;

pub trait Value: 'static {
    fn base(&self) -> &Row;
    fn from_input(row: &crate::api::Row, payload: &[u8]) -> Result<Self>
    where
        Self: Sized;
    fn output(&self) -> crate::api::Row {
        self.base().output()
    }
    fn body(&self, _: &mut crate::api::Outcome) {}
    fn bonus(&self) -> Option<u64> {
        None
    }
    fn digest(out: &mut crate::api::Outcome, id: Id, row: Option<&Self>, kind: u8) -> bool
    where
        Self: Sized,
    {
        let accepted = out.row(id.0, row.map(Value::base), kind);
        if accepted
            && kind != 0
            && let Some(bonus) = row.and_then(Value::bonus)
        {
            out.mix(bonus)
        }
        if accepted
            && kind == 2
            && let Some(row) = row
        {
            row.body(out)
        }
        accepted
    }
}
impl Value for Row {
    fn base(&self) -> &Row {
        self
    }
    fn from_input(row: &crate::api::Row, _: &[u8]) -> Result<Self> {
        Self::from_input(row)
    }
}
impl Value for crate::model::VersionedRow {
    fn base(&self) -> &Row {
        &self.base
    }
    fn from_input(row: &crate::api::Row, _: &[u8]) -> Result<Self> {
        Ok(Self {
            base: Row::from_input(row)?,
            bonus: row.bonus,
        })
    }
    fn output(&self) -> crate::api::Row {
        self.output()
    }
    fn bonus(&self) -> Option<u64> {
        Some(self.bonus)
    }
}

#[cfg(not(any(feature = "hylix", feature = "minima")))]
pub trait Stored: Value + cdk_rsx_engine_nyxus::NyxusData {}
#[cfg(not(any(feature = "hylix", feature = "minima")))]
impl<T: Value + cdk_rsx_engine_nyxus::NyxusData> Stored for T {}
#[cfg(feature = "hylix")]
pub trait Stored: Value + cdk_rsx_engine_hylix::HylixValue {}
#[cfg(feature = "hylix")]
impl<T: Value + cdk_rsx_engine_hylix::HylixValue> Stored for T {}
#[cfg(feature = "minima")]
pub trait Stored: Value + cdk_rsx_engine_minima::Fixed {}
#[cfg(feature = "minima")]
impl<T: Value + cdk_rsx_engine_minima::Fixed> Stored for T {}

pub fn rows_new<R: Stored>(resources: &Resources) -> Result<Rows<R>> {
    #[cfg(not(feature = "minima"))]
    {
        let _ = resources;
        Ok(Rows::new())
    }
    #[cfg(feature = "minima")]
    {
        resources.with(|storage, _| {
            Ok(Rows {
                slots: cdk_rsx_collections_minima::SlotArena::new(storage)
                    .map_err(|_| Error::Resource)?,
                directory: cdk_rsx_collections::nyxus::Map::new(),
            })
        })
    }
}
pub fn len<R: Stored>(rows: &Rows<R>) -> usize {
    #[cfg(not(feature = "minima"))]
    {
        rows.len()
    }
    #[cfg(feature = "minima")]
    {
        rows.directory.len()
    }
}
pub fn with<R: Stored, T>(
    rows: &Rows<R>,
    key: Id,
    resources: &Resources,
    read: impl FnOnce(Option<&R>) -> Result<T>,
) -> Result<T> {
    #[cfg(not(any(feature = "hylix", feature = "minima")))]
    {
        let _ = resources;
        read(rows.get(&key))
    }
    #[cfg(feature = "hylix")]
    {
        let _ = resources;
        let row = rows.get(&Encoded(key));
        read(row.as_deref())
    }
    #[cfg(feature = "minima")]
    {
        let Some(&(index, generation)) = rows.directory.get(&key) else {
            return read(None);
        };
        let id = cdk_rsx_collections_minima::SlotId::new(rows.slots.identity(), index, generation)
            .map_err(|_| Error::Corrupt)?;
        let row = resources.with(|storage, workspace| {
            rows.slots
                .get(storage, id, workspace)
                .map_err(|_| Error::Corrupt)?
                .ok_or(Error::Corrupt)
        })?;
        read(Some(&row))
    }
}
pub fn contains<R: Stored>(rows: &Rows<R>, key: Id, resources: &Resources) -> Result<bool> {
    #[cfg(not(any(feature = "hylix", feature = "minima")))]
    {
        let _ = resources;
        Ok(rows.contains_key(&key))
    }
    #[cfg(feature = "hylix")]
    {
        let _ = resources;
        Ok(rows.contains_by(|saved| saved.0.cmp(&key)))
    }
    #[cfg(feature = "minima")]
    {
        let Some(&(index, generation)) = rows.directory.get(&key) else {
            return Ok(false);
        };
        let id = cdk_rsx_collections_minima::SlotId::new(rows.slots.identity(), index, generation)
            .map_err(|_| Error::Corrupt)?;
        let resources = resources.inner.as_ref().ok_or(Error::Resource)?;
        let storage = resources
            .storage
            .try_borrow()
            .map_err(|_| Error::Resource)?;
        if !storage.same_root(&resources.root) {
            return Err(Error::Resource);
        }
        if !rows
            .slots
            .contains(&*storage, id)
            .map_err(|_| Error::Corrupt)?
        {
            return Err(Error::Corrupt);
        }
        Ok(true)
    }
}
pub fn put<R: Stored>(rows: &mut Rows<R>, key: Id, row: R, resources: &Resources) -> Result<()> {
    #[cfg(not(any(feature = "hylix", feature = "minima")))]
    {
        let _ = resources;
        drop(rows.insert(key, row));
    }
    #[cfg(feature = "hylix")]
    {
        let _ = resources;
        if let Some(old) = rows.insert(Encoded(key), row) {
            cdk_rsx_collections::hylix::retire(old);
        }
    }
    #[cfg(feature = "minima")]
    {
        if let Some(&(index, generation)) = rows.directory.get(&key) {
            let id =
                cdk_rsx_collections_minima::SlotId::new(rows.slots.identity(), index, generation)
                    .map_err(|_| Error::Corrupt)?;
            if !resources.with(|storage, workspace| {
                rows.slots
                    .set(storage, id, &row, workspace)
                    .map_err(|_| Error::Corrupt)
            })? {
                return Err(Error::Corrupt);
            }
        } else {
            let id = resources.with(|storage, workspace| {
                rows.slots
                    .allocate(storage, &row, workspace)
                    .map_err(|_| Error::Resource)
            })?;
            if rows
                .directory
                .insert(key, (id.index(), id.generation()))
                .is_some()
            {
                return Err(Error::Corrupt);
            }
        }
    }
    Ok(())
}
pub fn remove<R: Stored>(rows: &mut Rows<R>, key: Id, resources: &Resources) -> Result<()> {
    #[cfg(not(any(feature = "hylix", feature = "minima")))]
    {
        let _ = resources;
        rows.remove(&key).ok_or(Error::Corrupt)?;
    }
    #[cfg(feature = "hylix")]
    {
        let _ = resources;
        cdk_rsx_collections::hylix::retire(rows.remove(&Encoded(key)).ok_or(Error::Corrupt)?);
    }
    #[cfg(feature = "minima")]
    {
        let &(index, generation) = rows.directory.get(&key).ok_or(Error::Corrupt)?;
        let id = cdk_rsx_collections_minima::SlotId::new(rows.slots.identity(), index, generation)
            .map_err(|_| Error::Corrupt)?;
        resources.with(|storage, workspace| {
            rows.slots
                .remove(storage, id, workspace)
                .map_err(|_| Error::Corrupt)?
                .ok_or(Error::Corrupt)
                .map(drop)
        })?;
        rows.directory.remove(&key).ok_or(Error::Corrupt)?;
    }
    Ok(())
}
pub fn clear<R: Stored>(rows: &mut Rows<R>, resources: &Resources) -> Result<()> {
    let old = core::mem::replace(rows, rows_new(resources)?);
    retire(old);
    Ok(())
}
pub fn retire<R: Stored>(rows: Rows<R>) {
    #[cfg(feature = "hylix")]
    cdk_rsx_collections::hylix::retire(rows);
    #[cfg(not(feature = "hylix"))]
    drop(rows);
}
pub fn bounds<K: Ord + Copy>(
    mut bounds: (Bound<K>, Bound<K>),
    after: Option<K>,
) -> (Bound<K>, Bound<K>) {
    if let Some(after) = after {
        bounds.0 = match bounds.0 {
            Bound::Unbounded => Bound::Excluded(after),
            Bound::Included(k) if after >= k => Bound::Excluded(after),
            Bound::Excluded(k) if after > k => Bound::Excluded(after),
            b => b,
        };
    }
    bounds
}
pub fn empty<K: Ord>(bounds: &(Bound<K>, Bound<K>)) -> bool {
    match (&bounds.0, &bounds.1) {
        (Bound::Included(a), Bound::Included(b)) => a > b,
        (Bound::Included(a) | Bound::Excluded(a), Bound::Included(b) | Bound::Excluded(b)) => {
            a >= b
        }
        _ => false,
    }
}
pub fn keys<R: Stored>(
    rows: &Rows<R>,
    range: (Bound<Id>, Bound<Id>),
    after: Option<Id>,
    limit: usize,
) -> Vec<Id> {
    let mut out = Vec::new();
    key_visit(rows, range, after, limit, |id| {
        out.push(id);
        Ok(true)
    })
    .expect("infallible direct keys");
    out
}
pub fn key_visit<R: Stored>(
    rows: &Rows<R>,
    range: (Bound<Id>, Bound<Id>),
    after: Option<Id>,
    limit: usize,
    mut run: impl FnMut(Id) -> Result<bool>,
) -> Result<usize> {
    let range = bounds(range, after);
    if limit == 0 || empty(&range) {
        return Ok(0);
    }
    let mut n = 0;
    #[cfg(not(any(feature = "hylix", feature = "minima")))]
    {
        for (&id, _) in rows.range(range).take(limit) {
            n += 1;
            if !run(id)? {
                break;
            }
        }
    }
    #[cfg(feature = "hylix")]
    {
        for (id, _) in rows
            .range((range.0.map(Encoded), range.1.map(Encoded)))
            .take(limit)
        {
            n += 1;
            if !run(id.0)? {
                break;
            }
        }
    }
    #[cfg(feature = "minima")]
    {
        for (&id, _) in rows.directory.range(range).take(limit) {
            n += 1;
            if !run(id)? {
                break;
            }
        }
    }
    Ok(n)
}
pub fn visit<R: Stored>(
    rows: &Rows<R>,
    range: (Bound<Id>, Bound<Id>),
    after: Option<Id>,
    limit: usize,
    resources: &Resources,
    mut run: impl FnMut(Id, &R) -> Result<bool>,
) -> Result<usize> {
    let range = bounds(range, after);
    if limit == 0 || empty(&range) {
        return Ok(0);
    }
    let mut count = 0;
    #[cfg(not(any(feature = "hylix", feature = "minima")))]
    {
        let _ = resources;
        for (&id, row) in rows.range(range).take(limit) {
            count += 1;
            if !run(id, row)? {
                break;
            }
        }
    }
    #[cfg(feature = "hylix")]
    {
        let _ = resources;
        for (id, row) in rows
            .range((range.0.map(Encoded), range.1.map(Encoded)))
            .take(limit)
        {
            count += 1;
            if !run(id.0, &row)? {
                break;
            }
        }
    }
    #[cfg(feature = "minima")]
    {
        for (&id, _) in rows.directory.range(range).take(limit) {
            count += 1;
            let keep = with(rows, id, resources, |row| {
                run(id, row.ok_or(Error::Corrupt)?)
            })?;
            if !keep {
                break;
            }
        }
    }
    Ok(count)
}

#[cfg(not(any(feature = "hylix", feature = "minima")))]
pub struct ReadValue<'a, R: Stored>(&'a R);
#[cfg(feature = "hylix")]
pub struct ReadValue<'a, R: Stored>(cdk_rsx_collections::hylix::Read<'a, R>);
#[cfg(feature = "minima")]
pub struct ReadValue<'a, R: Stored>(R, core::marker::PhantomData<&'a R>);
impl<R: Stored> core::ops::Deref for ReadValue<'_, R> {
    type Target = R;
    fn deref(&self) -> &R {
        &self.0
    }
}
pub fn cursor<'a, R: Stored>(
    rows: &'a Rows<R>,
    range: (Bound<Id>, Bound<Id>),
    after: Option<Id>,
    resources: &'a Resources,
) -> impl Iterator<Item = Result<(Id, ReadValue<'a, R>)>> + 'a {
    let range = bounds(range, after);
    let valid = !empty(&range);
    #[cfg(not(any(feature = "hylix", feature = "minima")))]
    {
        let _ = resources;
        valid
            .then(|| rows.range(range))
            .into_iter()
            .flatten()
            .map(|(&id, row)| Ok((id, ReadValue(row))))
    }
    #[cfg(feature = "hylix")]
    {
        let _ = resources;
        valid
            .then(|| rows.range((range.0.map(Encoded), range.1.map(Encoded))))
            .into_iter()
            .flatten()
            .map(|(id, row)| Ok((id.0, ReadValue(row))))
    }
    #[cfg(feature = "minima")]
    {
        valid
            .then(|| rows.directory.range(range))
            .into_iter()
            .flatten()
            .map(move |(&key, &(index, generation))| {
                let id = cdk_rsx_collections_minima::SlotId::new(
                    rows.slots.identity(),
                    index,
                    generation,
                )
                .map_err(|_| Error::Corrupt)?;
                let row = resources.with(|storage, workspace| {
                    rows.slots
                        .get(storage, id, workspace)
                        .map_err(|_| Error::Corrupt)?
                        .ok_or(Error::Corrupt)
                })?;
                Ok((key, ReadValue(row, core::marker::PhantomData)))
            })
    }
}
pub struct Bounded<I> {
    source: Option<I>,
    remaining: usize,
}
impl<I> Bounded<I> {
    pub fn new(source: I, limit: usize) -> Self {
        Self {
            source: (limit != 0).then_some(source),
            remaining: limit,
        }
    }
}
impl<I: Iterator> Iterator for Bounded<I> {
    type Item = I::Item;
    fn next(&mut self) -> Option<Self::Item> {
        if self.remaining == 0 {
            self.source = None;
            return None;
        }
        let item = self.source.as_mut()?.next();
        if item.is_some() {
            self.remaining -= 1;
            if self.remaining == 0 {
                self.source = None
            }
        } else {
            self.source = None;
            self.remaining = 0
        }
        item
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        (
            0,
            Some(if self.source.is_some() {
                self.remaining
            } else {
                0
            }),
        )
    }
}

pub fn index_new<K: Key>() -> Index<K> {
    Index::new()
}
pub fn index_len<K: Key>(index: &Index<K>) -> usize {
    index.len()
}
pub fn index_insert<K: Key>(index: &mut Index<K>, key: K, id: Id) {
    #[cfg(not(feature = "hylix"))]
    assert!(index.insert((key, id)), "direct index duplicate");
    #[cfg(feature = "hylix")]
    assert!(index.insert(Encoded((key, id))), "direct index duplicate");
}
pub fn index_remove<K: Key>(index: &mut Index<K>, key: K, id: Id) {
    #[cfg(not(feature = "hylix"))]
    assert!(index.remove(&(key, id)), "direct index missing");
    #[cfg(feature = "hylix")]
    assert!(index.remove(&Encoded((key, id))), "direct index missing");
}
pub fn index_clear<K: Key>(index: &mut Index<K>) {
    index.clear()
}
pub fn index_visit<K: Key>(
    index: &Index<K>,
    range: (Bound<K>, Bound<K>),
    after: Option<(K, Id)>,
    limit: usize,
    mut visit: impl FnMut(K, Id) -> Result<bool>,
) -> Result<usize> {
    if limit == 0 {
        return Ok(0);
    }
    let low = match range.0 {
        Bound::Unbounded => Bound::Unbounded,
        Bound::Included(k) => Bound::Included((k, Id(0))),
        Bound::Excluded(k) => Bound::Excluded((k, Id(u64::MAX))),
    };
    let high = match range.1 {
        Bound::Unbounded => Bound::Unbounded,
        Bound::Included(k) => Bound::Included((k, Id(u64::MAX))),
        Bound::Excluded(k) => Bound::Excluded((k, Id(0))),
    };
    let range = bounds((low, high), after);
    if empty(&range) {
        return Ok(0);
    }
    let mut count = 0;
    #[cfg(not(feature = "hylix"))]
    {
        for &(key, id) in index.range(range).take(limit) {
            count += 1;
            if !visit(key, id)? {
                break;
            }
        }
    }
    #[cfg(feature = "hylix")]
    {
        for entry in index
            .range((range.0.map(Encoded), range.1.map(Encoded)))
            .take(limit)
        {
            count += 1;
            if !visit(entry.0.0, entry.0.1)? {
                break;
            }
        }
    }
    Ok(count)
}
pub fn index_range<K: Key>(
    index: &Index<K>,
    range: (Bound<K>, Bound<K>),
    after: Option<(K, Id)>,
    limit: usize,
) -> Vec<(K, Id)> {
    let mut out = Vec::new();
    index_visit(index, range, after, limit, |key, id| {
        out.push((key, id));
        Ok(true)
    })
    .expect("infallible direct range");
    out
}
pub fn conflict<K: Key>(index: &Index<K>, key: K, skip: Option<Id>) -> Option<Id> {
    let mut found = None;
    index_visit(
        index,
        (Bound::Included(key), Bound::Included(key)),
        None,
        2,
        |_, id| {
            if Some(id) != skip {
                found = Some(id);
                Ok(false)
            } else {
                Ok(true)
            }
        },
    )
    .expect("infallible direct conflict");
    found
}

/// Consume ascending primary entries without n fresh root searches. The safe
/// cursor checks each append; it is not claimed to be std's private bulk builder.
#[cfg(not(any(feature = "hylix", feature = "minima")))]
pub fn map_values<R: Stored, N: Stored>(
    source: Rows<R>,
    _: &Resources,
    mut convert: impl FnMut(R) -> Result<N>,
) -> Result<Rows<N>> {
    let mut target = Rows::new();
    {
        let mut cursor = target.lower_bound_mut(Bound::Unbounded);
        for (id, row) in source {
            cursor
                .insert_before(id, convert(row)?)
                .map_err(|_| Error::Corrupt)?;
        }
    }
    Ok(target)
}
#[cfg(feature = "minima")]
pub fn map_values<R: Stored, N: Stored>(
    source: Rows<R>,
    resources: &Resources,
    mut convert: impl FnMut(R) -> Result<N>,
) -> Result<Rows<N>> {
    let mut target = rows_new(resources)?;
    for (&id, &(index, generation)) in source.directory.iter() {
        let slot =
            cdk_rsx_collections_minima::SlotId::new(source.slots.identity(), index, generation)
                .map_err(|_| Error::Corrupt)?;
        let row = resources.with(|storage, workspace| {
            source
                .slots
                .get(storage, slot, workspace)
                .map_err(|_| Error::Corrupt)?
                .ok_or(Error::Corrupt)
        })?;
        put(&mut target, id, convert(row)?, resources)?;
    }
    drop(source);
    Ok(target)
}
#[cfg(feature = "hylix")]
pub fn map_owned_values<R: Stored, N: Stored>(
    mut source: Rows<R>,
    mut convert: impl for<'s> FnMut(
        &'s cdk_rsx_collections::hylix::ownership::Owners,
        cdk_rsx_collections::hylix::ownership::Owned<'s, R>,
    ) -> Result<cdk_rsx_collections::hylix::ownership::Owned<'s, N>>,
) -> Rows<N> {
    use cdk_rsx_collections::hylix::{ownership, transform};
    let mut target = Rows::new();
    ownership::scope(|owners| {
        drop(
            transform::values(owners, owners.take(&mut source), |row| {
                convert(owners, row)
                    .unwrap_or_else(|e| panic!("direct value migration refused: {e:?}"))
            })
            .replace(&mut target),
        );
    });
    target
}

pub fn index_cursor<K: Key>(
    index: &Index<K>,
    range: (Bound<K>, Bound<K>),
    after: Option<(K, Id)>,
) -> impl Iterator<Item = (K, Id)> + '_ {
    let low = match range.0 {
        Bound::Unbounded => Bound::Unbounded,
        Bound::Included(k) => Bound::Included((k, Id(0))),
        Bound::Excluded(k) => Bound::Excluded((k, Id(u64::MAX))),
    };
    let high = match range.1 {
        Bound::Unbounded => Bound::Unbounded,
        Bound::Included(k) => Bound::Included((k, Id(u64::MAX))),
        Bound::Excluded(k) => Bound::Excluded((k, Id(0))),
    };
    let range = bounds((low, high), after);
    let valid = !empty(&range);
    #[cfg(not(feature = "hylix"))]
    {
        valid
            .then(|| index.range(range))
            .into_iter()
            .flatten()
            .copied()
    }
    #[cfg(feature = "hylix")]
    {
        valid
            .then(|| index.range((range.0.map(Encoded), range.1.map(Encoded))))
            .into_iter()
            .flatten()
            .map(|entry| entry.0)
    }
}

/// A unique key has exactly one owner. A map omits the redundant PK from
/// comparison and encoding of the lookup key; it retains all ordered reads.
pub fn unique_get<K: Key>(index: &Unique<K>, key: K) -> Option<Id> {
    #[cfg(not(feature = "hylix"))]
    {
        index.get(&key).copied()
    }
    #[cfg(feature = "hylix")]
    {
        index.get(&Encoded(key)).map(|id| id.0)
    }
}
pub fn unique_insert<K: Key>(index: &mut Unique<K>, key: K, id: Id) {
    #[cfg(not(feature = "hylix"))]
    assert!(index.insert(key, id).is_none(), "direct unique duplicate");
    #[cfg(feature = "hylix")]
    assert!(
        index.insert(Encoded(key), Encoded(id)).is_none(),
        "direct unique duplicate"
    );
}
pub fn unique_remove<K: Key>(index: &mut Unique<K>, key: K, id: Id) {
    #[cfg(not(feature = "hylix"))]
    assert_eq!(index.remove(&key), Some(id), "direct unique missing");
    #[cfg(feature = "hylix")]
    assert!(
        index.remove(&Encoded(key)).is_some_and(|old| old.0 == id),
        "direct unique missing"
    );
}
pub fn unique_cursor<K: Key>(
    index: &Unique<K>,
    mut range: (Bound<K>, Bound<K>),
    after: Option<(K, Id)>,
) -> impl Iterator<Item = (K, Id)> + '_ {
    if let Some((after, _)) = after {
        range.0 = match range.0 {
            Bound::Unbounded => Bound::Included(after),
            Bound::Included(k) if after > k => Bound::Included(after),
            Bound::Excluded(k) if after > k => Bound::Included(after),
            bound => bound,
        };
    }
    let valid = !empty(&range);
    #[cfg(not(feature = "hylix"))]
    let source = valid
        .then(|| index.range(range))
        .into_iter()
        .flatten()
        .map(|(&key, &id)| (key, id));
    #[cfg(feature = "hylix")]
    let source = valid
        .then(|| index.range((range.0.map(Encoded), range.1.map(Encoded))))
        .into_iter()
        .flatten()
        .map(|(key, id)| (key.0, id.0));
    source.skip_while(move |entry| after.is_some_and(|after| *entry <= after))
}
