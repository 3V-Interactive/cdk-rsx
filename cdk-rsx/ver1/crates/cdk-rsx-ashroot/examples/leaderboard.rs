//! Native, runnable example: `cargo run --example leaderboard` in the pinned env.
//!
//! The application owns one opaque database child. Ashroot owns all row/index
//! memory; callers cannot mutate a stored Player or change its indexes directly.
#![feature(allocator_ext, core_intrinsics, rustc_attrs, type_info)]
#![allow(internal_features)]

use cdk_rsx_ashroot::{
    Database, Desc, Descending, I0, Text,
    backend::{Nyxus, Resources},
};
use cdk_rsx_engine_nyxus::NyxusData;
use cdk_rsx_store::Store;
use core::ops::Bound::Unbounded;

const POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!();

#[derive(NyxusData)]
struct Player {
    name: Text<24>,
    score: u32,
}
cdk_rsx_ashroot::projection! {
    ByScore for Players[I0] -> u32 {
        dependencies: [POLICY], project: |player| Ok(Some(player.score)),
    }
}
// SAFETY: rows have no mutable aliases and projection is a pure field read.
cdk_rsx_ashroot::table! { unsafe Players {
    key: u64, row: Player, backend: Nyxus, position: I0,
    indexes: cdk_rsx_ashroot::list![Descending<ByScore>], policy: POLICY,
} }
cdk_rsx_ashroot::database! { Leaderboard { key: u64, tables: [Players], policy: POLICY } }

mod app {
    use super::*;
    use cdk_rsx_store::Actor;

    cdk_rsx_store::module_memory! {
        owner = crate::app,
        data = (),
        dependencies = [POLICY];
        pub(crate) struct Memory;
        pub struct Children { board: cdk_rsx_ashroot::Memory<Leaderboard> }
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
