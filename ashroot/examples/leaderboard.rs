//! Native, runnable example: `cargo run --example leaderboard` in the pinned env.
//!
//! The application owns one opaque database child. Ashroot owns all row/index
//! memory; callers cannot mutate a stored Player or change its indexes directly.
#![feature(allocator_ext, core_intrinsics, rustc_attrs, type_info)]
#![allow(internal_features)]

use ashroot::{
    Database, DatabaseSpec, Desc, Descending, I0, Projection, Result, TableSpec, Text,
    backend::{Nyxus, Resources},
};
use cdk_rsx_engine_nyxus::NyxusData;
use cdk_rsx_store::Store;
use core::ops::Bound::Unbounded;

const POLICY: [u8; 32] = cdk_rsx_memory_abi::semantic_source(
    "leaderboard-example-v1",
    &[include_str!("leaderboard.rs")],
);

#[derive(NyxusData)]
struct Player {
    name: Text<24>,
    score: u32,
}
struct Players;
struct ByScore;
struct Leaderboard;

impl Projection<Players> for ByScore {
    type Key = u32;
    type Position = I0;
    const POLICY: [u8; 32] = POLICY;
    fn project(player: &Player) -> Result<Option<u32>> {
        Ok(Some(player.score))
    }
}
unsafe impl TableSpec for Players {
    type Key = u64;
    type Row = Player;
    type Backend = Nyxus;
    type Indexes = ashroot::list![Descending<ByScore>,];
    type Position = I0;
    const POLICY: [u8; 32] = POLICY;
}
impl DatabaseSpec for Leaderboard {
    type Key = u64;
    type Tables = ashroot::list![Players,];
    const POLICY: [u8; 32] = POLICY;
}

mod app {
    use super::*;
    use cdk_rsx_store::Actor;

    ashroot::memory! {
        owner = crate::app,
        data = (),
        dependencies = [POLICY];
        pub(crate) struct Memory;
        pub struct Children { board: ashroot::Memory<Leaderboard> }
    }

    pub fn install() -> (Actor<Memory>, Database<Leaderboard>) {
        let actor = Store::default()
            .install(&KEY, |scope| {
                let root = scope.create(&KEY, ())?;
                root.reference().children(scope, &KEY)?.board.attach(
                    scope,
                    Database::<Leaderboard>::create(scope, &Resources::default()).unwrap(),
                )?;
                Ok(root)
            })
            .unwrap();
        let board = actor
            .read(|scope, root| {
                let reference = root.children(scope, &KEY)?.board.reference(scope)?.unwrap();
                Ok(Database::bind(scope, reference, Resources::default()).unwrap())
            })
            .unwrap();
        (actor, board)
    }
}

fn main() {
    let (actor, board) = app::install();
    actor
        .with(|scope, _| {
            board
                .insert::<Players>(
                    scope,
                    1,
                    Player {
                        name: Text::new("Ada").unwrap(),
                        score: 70,
                    },
                )
                .unwrap();
            board
                .insert::<Players>(
                    scope,
                    2,
                    Player {
                        name: Text::new("Grace").unwrap(),
                        score: 90,
                    },
                )
                .unwrap();
            // Replacement maintains the descending score index automatically.
            board
                .replace::<Players>(
                    scope,
                    1,
                    Player {
                        name: Text::new("Ada").unwrap(),
                        score: 100,
                    },
                )
                .unwrap();
            Ok(())
        })
        .unwrap();

    actor
        .read(|scope, _| {
            board
                .read::<Players, _>(scope, |table| {
                    let mut leaders = [(Desc(0), 0); 100];
                    let count = table.index::<ByScore>().scan(
                        (Unbounded, Unbounded),
                        None,
                        &mut leaders,
                    )?;
                    for (rank, (_, id)) in leaders[..count].iter().enumerate() {
                        table.with_row(*id, |player| {
                            let player = player.unwrap();
                            println!("{}. {}: {}", rank + 1, player.name.as_str(), player.score);
                        })?;
                    }
                    Ok(())
                })
                .unwrap();
            Ok(())
        })
        .unwrap();
}
