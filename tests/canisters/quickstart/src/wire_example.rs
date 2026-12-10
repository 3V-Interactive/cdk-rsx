//! Optional methods for the installed Wire evolution rehearsal.
use crate::root;
use cdk_rsx::wire::{self, upstream::Wire};

const PAGE_LIMITS: wire::Limits = wire::Limits {
    bytes: if cfg!(feature = "wire-evolution-v2") {
        512
    } else {
        128
    },
    ..wire::DEFAULT_LIMITS
};

#[derive(Wire)]
#[wire(crate = "::cdk_rsx::wire::upstream")]
struct PutScore {
    player: u64,
    score: u32,
    #[cfg(all(
        feature = "wire-evolution-v2",
        not(feature = "wire-evolution-breaking")
    ))]
    #[wire(id = 1)]
    overwrite: Option<bool>,
    #[cfg(feature = "wire-evolution-breaking")]
    #[wire(id = 1, required)]
    overwrite: bool,
}

#[derive(Wire)]
#[wire(crate = "::cdk_rsx::wire::upstream")]
struct PageRequest {
    first_player: u64,
    #[cfg(feature = "wire-evolution-v2")]
    #[wire(id = 1)]
    include_labels: Option<bool>,
}

#[derive(Wire)]
#[wire(crate = "::cdk_rsx::wire::upstream")]
struct ScorePage {
    rows: Vec<ScoreRow>,
}

#[derive(Wire)]
#[wire(crate = "::cdk_rsx::wire::upstream")]
struct ScoreRow {
    player: u64,
    score: u32,
    #[cfg(feature = "wire-evolution-v2")]
    #[wire(id = 1)]
    label: Option<String>,
}

#[cdk_rsx::update(guard = cdk_rsx::guards::controller)]
fn put_score(#[evolve] request: PutScore) -> bool {
    #[cfg(not(feature = "wire-evolution-v2"))]
    let overwrite = true;
    #[cfg(all(
        feature = "wire-evolution-v2",
        not(feature = "wire-evolution-breaking")
    ))]
    let overwrite = request.overwrite.unwrap_or(true);
    #[cfg(feature = "wire-evolution-breaking")]
    let overwrite = request.overwrite;

    root::with(|app| {
        let scores = app.scores();
        if !overwrite && scores.get(request.player)?.is_some() {
            return Ok(false);
        }
        scores.put(request.player, request.score)?;
        Ok(true)
    })
}

#[cdk_rsx::query(evolve_reply, response_limits = PAGE_LIMITS)]
fn score_page(#[evolve] request: PageRequest) -> ScorePage {
    #[cfg(feature = "wire-evolution-v2")]
    let include_labels =
        cfg!(feature = "wire-evolution-breaking") || request.include_labels.unwrap_or(false);

    root::read(|app| {
        let rows = app
            .scores()
            .page(request.first_player)?
            .into_iter()
            .map(|(player, score)| ScoreRow {
                player,
                score,
                #[cfg(feature = "wire-evolution-v2")]
                label: include_labels.then(|| format!("Club scoreboard entry {player}")),
            })
            .collect();
        Ok(ScorePage { rows })
    })
}
