//! A community venue desk that records decisions from a generated Takt workflow.
#![cfg_attr(not(target_family = "wasm"), allow(dead_code, unused_imports))]
#![feature(arbitrary_self_types_pointers)]

mod root;
mod workflows;

use cdk_rsx_takt::{Error, Problem, Status};
use workflows::permit::{Operations, generated, memory::current as Permit};

#[cdk_rsx::dto]
pub struct VenueApplication {
    pub expected_guests: u16,
    pub hours: u8,
    pub plan_submitted: bool,
}

#[cdk_rsx::dto]
pub enum SubmitError {
    InvalidApplication,
    Busy,
    PayloadTooLarge,
}

#[cdk_rsx::dto]
pub struct VenueDecision {
    pub definition: u32,
    pub requires_staffing: bool,
    pub requires_plan: bool,
}

#[cdk_rsx::update(guard = cdk_rsx::guards::controller)]
fn submit(application: VenueApplication) -> Result<u64, SubmitError> {
    if !(1..=1_000).contains(&application.expected_guests) || !(1..=24).contains(&application.hours)
    {
        return Err(SubmitError::InvalidApplication);
    }
    let input = Permit::Progress::Application(Permit::Application {
        expected_guests: application.expected_guests,
        hours: application.hours,
        plan_submitted: application.plan_submitted,
    });
    root::with(|app| {
        let engine = app.permits();
        let workflow = generated::Workflow::new(Operations);
        let id = match engine.send(&workflow, input, cdk_rsx::api::time(), 2)? {
            Ok(id) => id,
            Err(Problem::Busy) => return Ok(Err(SubmitError::Busy)),
            Err(Problem::PayloadTooLarge) => return Ok(Err(SubmitError::PayloadTooLarge)),
            Err(_) => return Err(Error::InvalidInput("unexpected permit admission outcome")),
        };
        // This local-only desk commits a decision in the submitting update.
        if !engine.snapshot(id)?.is_some_and(|snapshot| {
            matches!(
                snapshot.status,
                Status::Succeeded(Permit::Progress::Decision(_))
            )
        }) {
            return Err(Error::InvalidInput("permit workflow did not finish inline"));
        }
        Ok(Ok(id))
    })
}

#[cdk_rsx::query]
fn decision(id: u64) -> Option<VenueDecision> {
    root::read(|app| {
        Ok(app
            .permits()
            .status(id, cdk_rsx::api::time())?
            .and_then(|saved| {
                let Status::Succeeded(Permit::Progress::Decision(decision)) = saved.status else {
                    return None;
                };
                Some(VenueDecision {
                    definition: saved.version,
                    requires_staffing: decision.requires_staffing,
                    requires_plan: decision.requires_plan,
                })
            }))
    })
}
