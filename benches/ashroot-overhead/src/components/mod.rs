//! Prepared structure controls. Preconditions belong to benchmark case setup;
//! these primitives intentionally do not implement table integrity policies.
mod memory;
mod storage;
#[cfg(feature = "hylix")]
use crate::model::Encoded;
use crate::{
    api::{self, Outcome, Request, op},
    model::{self, Id, Row},
};
use cdk_rsx_ashroot::{Desc, Error, Result, Text};
use cdk_rsx_store::{Access, Detached, ModuleRef, Scope, binding::Service};
pub use memory::Memory;
pub use storage::Resources;

pub fn create<'s>(scope: &Scope<'s>, resources: &Resources) -> Result<Detached<'s, Memory>> {
    memory::create(scope, resources)
}
pub struct Components {
    handles: memory::Handles,
    resources: Resources,
}
impl Components {
    pub fn bind(
        access: &impl Access,
        reference: ModuleRef<Memory>,
        resources: Resources,
    ) -> Result<Self> {
        Ok(Self {
            handles: memory::Handles::bind(access, reference)?,
            resources,
        })
    }
}
pub struct View<'a, A: Access> {
    components: &'a Components,
    access: &'a A,
}
impl Service for Components {
    type View<'a, A: Access + 'a> = View<'a, A>;
    fn view<'a, A: Access + 'a>(&'a self, access: &'a A) -> Self::View<'a, A> {
        View {
            components: self,
            access,
        }
    }
}
impl<A: Access> View<'_, A> {
    pub fn page(&self, table: u8, after: Option<u64>, limit: u16) -> Result<Vec<(u64, api::Row)>> {
        let h = &self.components.handles;
        let page = |rows: &storage::Rows| {
            storage::page(rows, after, limit.min(256), &self.components.resources)
        };
        match table {
            240 => memory::read(h.primary, self.access, page),
            241 => memory::read(h.composed, self.access, |data| page(&data.rows)),
            242 | 243 | 246 => Ok(Vec::new()),
            244 => memory::read(h.sorted, self.access, page),
            #[cfg(feature = "minima")]
            245 => memory::read(h.grouped, self.access, page),
            _ => Err(Error::InvalidKey),
        }
    }
    pub fn index_page(
        &self,
        table: u8,
        index: u8,
        after: Option<(api::Key, u64)>,
        limit: u16,
    ) -> Result<Vec<(api::Key, u64)>> {
        let h = &self.components.handles;
        if matches!(table, 240 | 242 | 243 | 244 | 245) {
            return Ok(Vec::new());
        }
        if table == 241 {
            return memory::read(h.composed, self.access, |data| {
                four_page(&data.indexes, index, after, limit)
            });
        }
        if table != 246 {
            return Err(Error::InvalidKey);
        }
        let limit = limit.min(256);
        let number = |a| api::Key {
            a,
            ..Default::default()
        };
        match index {
            0 => memory::read(h.age, self.access, |set| {
                Ok(storage::index_page(
                    set,
                    after.map(|(k, id)| (k.a, Id(id))),
                    limit,
                    number,
                ))
            }),
            1 => memory::read(h.name, self.access, |set| {
                Ok(storage::index_page(
                    set,
                    after
                        .map(|(k, id)| Ok::<_, Error>((Text::new(&k.text)?, Id(id))))
                        .transpose()?,
                    limit,
                    |k| api::Key {
                        text: k.as_str().to_owned(),
                        ..Default::default()
                    },
                ))
            }),
            2 => memory::read(h.country, self.access, |set| {
                Ok(storage::index_page(
                    set,
                    after.map(|(k, id)| (k.a, Id(id))),
                    limit,
                    number,
                ))
            }),
            3 => memory::read(h.score, self.access, |set| {
                Ok(storage::index_page(
                    set,
                    after.map(|(k, id)| (Desc(k.a), Id(id))),
                    limit,
                    |k| number(k.0),
                ))
            }),
            _ => Err(Error::InvalidKey),
        }
    }
}
impl View<'_, Scope<'_>> {
    pub fn seed(&self, table: u8, start: u64, count: u16) -> Result<()> {
        if count > 256 {
            return Err(Error::Limit);
        }
        let h = &self.components.handles;
        let end = start.checked_add(count as u64).ok_or(Error::Limit)?;
        let seed_rows = |rows: &mut storage::Rows| {
            for key in start..end {
                let row = Row::from_input(&api::Row::seeded(key))?;
                storage::insert(rows, Id(key), row, &self.components.resources)?;
            }
            Ok(())
        };
        match table {
            240 => memory::write(h.primary, self.access, seed_rows),
            241 => memory::write(h.composed, self.access, |data| {
                for key in start..end {
                    let row = Row::from_input(&api::Row::seeded(key))?;
                    storage::insert(&mut data.rows, Id(key), row, &self.components.resources)?;
                    for i in 0..4 {
                        data.indexes.insert(i, Id(key), &row)?
                    }
                }
                Ok(())
            }),
            244 => memory::write(h.sorted, self.access, seed_rows),
            #[cfg(feature = "minima")]
            245 => memory::write(h.grouped, self.access, seed_rows),
            246 => {
                for key in start..end {
                    let row = Row::from_input(&api::Row::seeded(key))?;
                    for index in 0..4 {
                        self.insert_index(index, Id(key), &row)?
                    }
                }
                Ok(())
            }
            _ => Err(Error::InvalidKey),
        }
    }
    fn insert_index(&self, index: u8, id: Id, row: &Row) -> Result<()> {
        let h = &self.components.handles;
        match index {
            0 => memory::write(h.age, self.access, |set| {
                storage::index_insert(set, model::age(row), id);
                Ok(())
            }),
            1 => memory::write(h.name, self.access, |set| {
                storage::index_insert(set, model::name(row), id);
                Ok(())
            }),
            2 => memory::write(h.country, self.access, |set| {
                storage::index_insert(set, model::country(row), id);
                Ok(())
            }),
            3 => memory::write(h.score, self.access, |set| {
                storage::index_insert(set, Desc(model::score(row)), id);
                Ok(())
            }),
            _ => Err(Error::InvalidKey),
        }
    }
    pub fn run(&self, request: Request) -> Result<Outcome> {
        match request.op {
            op::PRIMITIVE_VALIDATE => {
                let row = Row::from_input(&request.row)?;
                model::validate(&row)?;
                Ok(Outcome::default())
            }
            op::PRIMITIVE_PROJECT => {
                let row = Row::from_input(&request.row)?;
                let mut out = Outcome::default();
                out.entry_parts(model::age(&row), 0, "", request.key);
                out.entry_parts(0, 0, model::name(&row).as_str(), request.key);
                out.entry_parts(model::country(&row), 0, "", request.key);
                out.entry_parts(model::score(&row), 0, "", request.key);
                Ok(out)
            }
            op::PRIMITIVE_UNIQUE_MAP | op::PRIMITIVE_UNIQUE_SET => unique(&request),
            op::PRIMITIVE_PRIMARY | op::PRIMITIVE_INDEX | op::PRIMITIVE_COMPOSED => {
                let row = Row::from_input(&request.row)?;
                let id = Id(request.key);
                if request.op == op::PRIMITIVE_INDEX && request.index > 3 {
                    return Err(Error::InvalidKey);
                }
                let h = &self.components.handles;
                let changed = match request.op {
                    op::PRIMITIVE_PRIMARY => {
                        memory::write(h.primary, self.access, |rows| {
                            storage::insert(rows, id, row, &self.components.resources)
                        })?;
                        1
                    }
                    op::PRIMITIVE_INDEX => {
                        self.insert_index(request.index, id, &row)?;
                        1
                    }
                    _ => {
                        memory::write(h.composed, self.access, |data| {
                            storage::insert(&mut data.rows, id, row, &self.components.resources)?;
                            for index in 0..4 {
                                data.indexes.insert(index, id, &row)?
                            }
                            Ok(())
                        })?;
                        5
                    }
                };
                Ok(Outcome {
                    changed,
                    ..Default::default()
                })
            }
            op::PRIMITIVE_SORTED_BUILD => {
                if request
                    .rows
                    .windows(2)
                    .any(|pair| Id(pair[0].0) >= Id(pair[1].0))
                {
                    return Err(Error::InvalidKey);
                }
                for (_, row) in &request.rows {
                    Text::<24>::new(&row.name)?;
                }
                memory::write(self.components.handles.sorted, self.access, |rows| {
                    if storage::len(rows) != 0 {
                        return Err(Error::DuplicatePrimary);
                    }
                    #[cfg(not(any(feature = "hylix", feature = "minima")))]
                    {
                        let mut end = rows.upper_bound_mut::<Id>(core::ops::Bound::Unbounded);
                        for (id, row) in &request.rows {
                            end.insert_before(Id(*id), Row::from_input(row)?)
                                .expect("prevalidated ascending component IDs");
                        }
                    }
                    #[cfg(feature = "hylix")]
                    for (id, row) in &request.rows {
                        storage::insert(
                            rows,
                            Id(*id),
                            Row::from_input(row)?,
                            &self.components.resources,
                        )?;
                    }
                    #[cfg(feature = "minima")]
                    {
                        // The eager bulk alternative includes both staging
                        // buffers and grouped stable-slot allocation in its
                        // measured cost, then appends the proved sorted IDs.
                        let values = request
                            .rows
                            .iter()
                            .map(|(_, row)| Row::from_input(row))
                            .collect::<Result<Vec<_>>>()?;
                        let slots = self.components.resources.with(|storage, workspace| {
                            rows.slots
                                .allocate_from_slice(storage, &values, workspace)
                                .map_err(|_| Error::Resource)
                        })?;
                        let mut end = rows
                            .directory
                            .upper_bound_mut::<Id>(core::ops::Bound::Unbounded);
                        for ((id, _), slot) in request.rows.iter().zip(slots) {
                            end.insert_before(Id(*id), (slot.index(), slot.generation()))
                                .expect("prevalidated ascending component IDs");
                        }
                    }
                    Ok(Outcome::scalar(request.rows.len() as u64))
                })
            }
            op::PRIMITIVE_GROUPED_READ => {
                #[cfg(feature = "minima")]
                {
                    memory::read(self.components.handles.grouped, self.access, |rows| {
                        grouped(rows, &self.components.resources, &request)
                    })
                }
                #[cfg(not(feature = "minima"))]
                {
                    Ok(Outcome::unsupported())
                }
            }
            _ => Ok(Outcome::unsupported()),
        }
    }
}

fn four_page(
    indexes: &memory::Four,
    index: u8,
    after: Option<(api::Key, u64)>,
    limit: u16,
) -> Result<Vec<(api::Key, u64)>> {
    let limit = limit.min(256);
    let number = |a| api::Key {
        a,
        ..Default::default()
    };
    Ok(match index {
        0 => storage::index_page(
            &indexes.age,
            after.map(|(k, id)| (k.a, Id(id))),
            limit,
            number,
        ),
        1 => storage::index_page(
            &indexes.name,
            after
                .map(|(k, id)| Ok::<_, Error>((Text::new(&k.text)?, Id(id))))
                .transpose()?,
            limit,
            |k| api::Key {
                text: k.as_str().to_owned(),
                ..Default::default()
            },
        ),
        2 => storage::index_page(
            &indexes.country,
            after.map(|(k, id)| (k.a, Id(id))),
            limit,
            number,
        ),
        3 => storage::index_page(
            &indexes.score,
            after.map(|(k, id)| (Desc(k.a), Id(id))),
            limit,
            |k| number(k.0),
        ),
        _ => return Err(Error::InvalidKey),
    })
}

/// The measured operation includes temporary construction, lookup and retirement.
/// This compares key representations; neither result is called coordination tax.
fn unique(request: &Request) -> Result<Outcome> {
    let wanted = Text::<24>::new(&request.row.name)?;
    #[cfg(not(feature = "hylix"))]
    type Map = cdk_rsx_collections::nyxus::Map<Text<24>, Id>;
    #[cfg(feature = "hylix")]
    type Map = cdk_rsx_collections::hylix::Map<Encoded<Text<24>>, Encoded<Id>>;
    if request.op == op::PRIMITIVE_UNIQUE_MAP {
        #[cfg(not(feature = "hylix"))]
        let mut map = Map::new();
        #[cfg(feature = "hylix")]
        let mut map = Temporary(Some(Map::new()));
        for (id, row) in &request.rows {
            let key = Text::<24>::new(&row.name)?;
            #[cfg(not(feature = "hylix"))]
            assert!(
                map.insert(key, Id(*id)).is_none(),
                "component unique names must be fresh"
            );
            #[cfg(feature = "hylix")]
            assert!(
                map.insert(Encoded(key), Encoded(Id(*id))).is_none(),
                "component unique names must be fresh"
            );
        }
        #[cfg(not(feature = "hylix"))]
        let value = map.get(&wanted).map_or(0, |id| id.0);
        #[cfg(feature = "hylix")]
        let value = map.get(&Encoded(wanted)).map_or(0, |id| id.0.0);
        drop(map);
        Ok(Outcome::scalar(value))
    } else {
        #[cfg(not(feature = "hylix"))]
        let mut set = storage::Index::<Text<24>>::new();
        #[cfg(feature = "hylix")]
        let mut set = Temporary(Some(storage::Index::<Text<24>>::new()));
        for (id, row) in &request.rows {
            storage::index_insert(&mut set, Text::<24>::new(&row.name)?, Id(*id));
        }
        // ID zero is a valid primary identity: query the full inclusive prefix.
        use core::ops::Bound::Included;
        #[cfg(not(feature = "hylix"))]
        let value = set
            .range((Included((wanted, Id(0))), Included((wanted, Id(u64::MAX)))))
            .next()
            .map_or(0, |(_, id)| id.0);
        #[cfg(feature = "hylix")]
        let value = set
            .range((
                Included(Encoded((wanted, Id(0)))),
                Included(Encoded((wanted, Id(u64::MAX)))),
            ))
            .next()
            .map_or(0, |entry| entry.0.1.0);
        drop(set);
        Ok(Outcome::scalar(value))
    }
}

/// Raw SDK trees have inert Hylix Drop. A private temporary owner guarantees
/// retirement on both successful observation and malformed external-key errors,
/// without adding a separate whole-input validation pass to either control.
#[cfg(feature = "hylix")]
struct Temporary<T: cdk_rsx_engine_hylix::HylixValue>(Option<T>);
#[cfg(feature = "hylix")]
impl<T: cdk_rsx_engine_hylix::HylixValue> core::ops::Deref for Temporary<T> {
    type Target = T;
    fn deref(&self) -> &T {
        self.0.as_ref().expect("live temporary tree")
    }
}
#[cfg(feature = "hylix")]
impl<T: cdk_rsx_engine_hylix::HylixValue> core::ops::DerefMut for Temporary<T> {
    fn deref_mut(&mut self) -> &mut T {
        self.0.as_mut().expect("live temporary tree")
    }
}
#[cfg(feature = "hylix")]
impl<T: cdk_rsx_engine_hylix::HylixValue> Drop for Temporary<T> {
    fn drop(&mut self) {
        if let Some(value) = self.0.take() {
            cdk_rsx_collections::hylix::retire(value)
        }
    }
}

#[cfg(feature = "minima")]
fn grouped(rows: &storage::Rows, resources: &Resources, request: &Request) -> Result<Outcome> {
    use cdk_rsx_collections_minima::SlotId;
    if request.limit == 0 || request.visits == 0 {
        return Ok(Outcome::default());
    }
    let count = request.keys.len().min(request.visits as usize);
    let mut addresses = Vec::new();
    let mut values = vec![None; count];
    for (position, &id) in request.keys.iter().take(count).enumerate() {
        if let Some(&(index, generation)) = rows.directory.get(&Id(id)) {
            let slot = SlotId::new(rows.slots.identity(), index, generation)
                .map_err(|_| Error::Corrupt)?;
            addresses.push((slot, position));
        }
    }
    addresses.sort_unstable_by_key(|(slot, position)| (slot.index(), *position));
    let ids: Vec<_> = addresses.iter().map(|(slot, _)| *slot).collect();
    resources.with(|storage, workspace| {
        let mut position = 0;
        let mut corrupt = false;
        rows.slots
            .get_many(
                storage,
                &ids,
                |_, row| {
                    if row.is_none() {
                        corrupt = true;
                        return false;
                    }
                    values[addresses[position].1] = row;
                    position += 1;
                    true
                },
                workspace,
            )
            .map_err(|_| Error::Corrupt)?;
        if corrupt {
            return Err(Error::Corrupt);
        }
        Ok(())
    })?;
    let mut out = Outcome::default();
    for (&id, row) in request
        .keys
        .iter()
        .zip(values.iter())
        .take(request.visits as usize)
    {
        if out.returned >= request.limit as u64 {
            break;
        }
        out.consumed += 1;
        out.row(id, row.as_ref(), request.filter);
    }
    Ok(out)
}

#[cfg(test)]
mod tests;
