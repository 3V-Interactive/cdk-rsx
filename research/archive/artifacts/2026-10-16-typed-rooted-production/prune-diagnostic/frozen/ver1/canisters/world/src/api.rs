//! Ordinary Candid values; callers never receive mutable memory handles.
use candid::{CandidType, Deserialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, CandidType, Deserialize)]
pub struct Rect {
    pub min_x: i64,
    pub min_y: i64,
    pub max_x: i64,
    pub max_y: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, CandidType, Deserialize)]
pub struct Entity {
    pub id: u64,
    pub name: String,
    pub area: Rect,
    pub energy: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, CandidType, Deserialize)]
pub struct SearchPage {
    pub entities: Vec<Entity>,
    pub next: Option<Vec<u8>>,
    pub visited_index_nodes: u32,
}

impl TryFrom<Rect> for cdk_rsx_store::collections::spatial::Rect {
    type Error = cdk_rsx_store::Error;

    fn try_from(area: Rect) -> Result<Self, Self::Error> {
        Self::new(area.min_x, area.min_y, area.max_x, area.max_y)
    }
}

impl From<crate::EntityView> for Entity {
    fn from(entity: crate::EntityView) -> Self {
        Self {
            id: entity.id,
            name: entity.name,
            area: Rect {
                min_x: entity.area.0,
                min_y: entity.area.1,
                max_x: entity.area.2,
                max_y: entity.area.3,
            },
            energy: entity.energy,
        }
    }
}

impl TryFrom<crate::QueryPage> for SearchPage {
    type Error = cdk_rsx_store::Error;

    fn try_from(page: crate::QueryPage) -> Result<Self, Self::Error> {
        Ok(Self {
            entities: page.entities.into_iter().map(Entity::from).collect(),
            next: page.next.map(|cursor| cursor.to_bytes()).transpose()?,
            visited_index_nodes: page.visited_index_nodes as u32,
        })
    }
}
