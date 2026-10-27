#![feature(arbitrary_self_types_pointers)]
//! Source generation grammar seeds, compared to its independent arithmetic oracle.
//! This checks generated typing/control execution, not IC transport or timing.
//! The fixture retains arithmetic input fields; its controlled handler replaces
//! the source participant wire request with the oracle participant outcome.
#![allow(dead_code, unused_variables, non_snake_case, non_upper_case_globals)]
use cdk_rsx_takt::{self as flow, Definition};
use std::{
    cell::RefCell,
    rc::Rc,
    task::{Context, Waker},
};
mod memory {

    #[repr(C)]
    #[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
    pub struct Input {
        pub id: u64,
        pub base: u64,
        pub fail: bool,
        pub wake: u64,
    }
    #[repr(C)]
    #[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
    pub struct Stage {
        pub input: Input,
        pub total: u64,
        pub anchor: u64,
        pub remaining: u64,
    }
    #[repr(C)]
    #[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
    pub struct Finished {
        pub id: u64,
        pub total: u64,
    }
    #[repr(C, u8)]
    #[derive(
        Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, cdk_rsx_takt::Progress,
    )]
    pub enum Progress {
        Input(Input) = 0,
        Stage(Stage) = 1,
        Finished(Finished) = 2,
    }
    #[repr(u8)]
    #[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
    pub enum Error {
        Temporary = 0,
    }

    impl cdk_rsx_common::PayloadSize for Progress {
        fn payload_bytes(&self) -> usize {
            16 + match self {
                Self::Input(_) => 69,
                Self::Stage(_) => 137,
                Self::Finished(_) => 44,
            }
        }
    }
    impl cdk_rsx_common::PayloadSize for Error {
        fn payload_bytes(&self) -> usize {
            16
        }
    }
    unsafe impl cdk_rsx_takt::memory::PayloadContract for Progress {
        const CONTRACT: [u8; 32] = cdk_rsx_memory_abi::semantic_source(
            concat!("generator-test/", module_path!(), "/Progress"),
            &[],
        );
    }
    unsafe impl cdk_rsx_takt::memory::PayloadContract for Error {
        const CONTRACT: [u8; 32] = cdk_rsx_memory_abi::semantic_source(
            concat!("generator-test/", module_path!(), "/Error"),
            &[],
        );
    }
    pub type Memory = flow::memory::v1::Workflow<Progress, Error>;
    use super::flow;
}
mod rules {
    use super::{flow, memory::*};
    pub fn all(_: &Error) -> bool {
        true
    }
    pub fn reject(x: &Input) -> Option<Input> {
        x.fail.then(|| x.clone())
    }
    pub fn accept(x: &Input) -> Option<Input> {
        Some(x.clone())
    }
    pub fn failure(_: &Input) -> Error {
        Error::Temporary
    }
    pub fn even(x: &Stage) -> Option<Stage> {
        (x.input.base % 2 == 0).then(|| x.clone())
    }
    pub fn other(x: &Stage) -> Option<Stage> {
        Some(x.clone())
    }
    pub fn again(x: &Stage) -> Option<Stage> {
        (x.remaining > 0).then(|| x.clone())
    }
    pub fn delay(x: &Stage) -> flow::Delay {
        flow::Delay::Until(x.input.wake)
    }
    pub fn caught(x: &Stage, _: &Error) -> Stage {
        Stage {
            total: x.total + 5,
            ..x.clone()
        }
    }
    pub fn merge(parent: &Stage, child: &Stage) -> Stage {
        Stage {
            total: parent.total + child.total.saturating_sub(child.anchor),
            ..parent.clone()
        }
    }
}
#[derive(Default)]
struct Counts {
    local: u64,
    attempts: u64,
    waits: u64,
}
mod operations {
    use super::*;
    use memory::*;
    pub const contract: flow::ParticipantContract = flow::ParticipantContract {
        id: "checks.fuzz.read.v1",
        safety: flow::Safety::ReadOnly,
        evidence: flow::Evidence::ReadOnly,
    };
    pub struct Operations {
        pub counts: Rc<RefCell<Counts>>,
        pub success: bool,
    }
    pub fn initialize(x: &Input) -> Stage {
        Stage {
            input: x.clone(),
            total: x.base,
            anchor: x.base,
            remaining: 0,
        }
    }
    pub fn add(x: &Stage, amount: u64) -> Stage {
        Stage {
            total: x.total + amount,
            ..x.clone()
        }
    }
    pub struct Transform<const KIND: u8, const VALUE: u64>;
    fn stage() -> flow::Port<Progress, Stage> {
        flow::Port {
            put: Progress::Stage,
            get: |p| {
                if let Progress::Stage(x) = p {
                    Some(x)
                } else {
                    None
                }
            },
        }
    }
    impl<const KIND: u8, const VALUE: u64> flow::ReadOperation<Progress> for Transform<KIND, VALUE> {
        type Input = Stage;
        type Output = Stage;
        fn input(&self) -> flow::Port<Progress, Stage> {
            stage()
        }
        fn output(&self) -> flow::Port<Progress, Stage> {
            stage()
        }
        fn run(&self, x: &Stage) -> Stage {
            match KIND {
                0 => add(x, VALUE),
                1 => Stage {
                    remaining: VALUE,
                    ..x.clone()
                },
                2 => Stage {
                    total: x.total + 1,
                    remaining: x.remaining.saturating_sub(1),
                    ..x.clone()
                },
                3 => Stage {
                    anchor: x.total,
                    ..x.clone()
                },
                _ => unreachable!(),
            }
        }
    }
    pub struct Finish;
    impl flow::ReadOperation<Progress> for Finish {
        type Input = Stage;
        type Output = Finished;
        fn input(&self) -> flow::Port<Progress, Stage> {
            stage()
        }
        fn output(&self) -> flow::Port<Progress, Finished> {
            flow::Port {
                put: Progress::Finished,
                get: |p| {
                    if let Progress::Finished(x) = p {
                        Some(x)
                    } else {
                        None
                    }
                },
            }
        }
        fn run(&self, x: &Stage) -> Finished {
            Finished {
                id: x.input.id,
                total: x.total,
            }
        }
    }
}
mod seed1 {
    include!("fixtures/fuzz/seed-1.rs");
}
mod seed2 {
    include!("fixtures/fuzz/seed-2.rs");
}
mod seed3 {
    include!("fixtures/fuzz/seed-3.rs");
}
mod seed4 {
    include!("fixtures/fuzz/seed-4.rs");
}
include!("fixtures/fuzz/implementations.rs");

fn run<W: Definition<Data = memory::Progress, Error = memory::Error>>(
    definition: &W,
    mut node: u32,
    mut input: memory::Progress,
    counts: &Rc<RefCell<Counts>>,
    budget: &mut usize,
) -> Result<memory::Progress, memory::Error> {
    let mut attempt = 1;
    loop {
        assert!(*budget > 0, "generated graph did not terminate");
        *budget -= 1;
        let context = flow::Context {
            key: flow::Key::default(),
            attempt,
            now: 0,
            call_timeout_millis: 10000,
            next_event: None,
        };
        let (reply, next) = match definition.step(node, &input, &context) {
            flow::Step::Next { node: next, data } => {
                node = next;
                input = data;
                attempt = 1;
                continue;
            }
            flow::Step::Succeed(data) => return Ok(data),
            flow::Step::Fail(error) => return Err(error),
            flow::Step::Wait { next, data, .. } => {
                counts.borrow_mut().waits += 1;
                node = next.unwrap();
                input = data;
                attempt = 1;
                continue;
            }
            flow::Step::Parallel { branches, next } => {
                let returned = branches
                    .into_iter()
                    .map(|(node, data)| run(definition, node, data, counts, budget))
                    .collect::<Result<Vec<_>, _>>()?;
                input = definition.join(node, &input, &returned);
                node = next.unwrap();
                attempt = 1;
                continue;
            }
            flow::Step::Local { reply, next } => (reply, next),
            flow::Step::Handler { next } => {
                let captured = Rc::new(RefCell::new(None));
                let sink = captured.clone();
                let mut future = definition
                    .handler(
                        node,
                        input.clone(),
                        context,
                        Rc::new(move |reply| {
                            *sink.borrow_mut() = Some(reply);
                        }),
                    )
                    .unwrap();
                assert!(
                    future
                        .as_mut()
                        .poll(&mut Context::from_waker(Waker::noop()))
                        .is_ready()
                );
                let reply = captured.borrow_mut().take().unwrap();
                let reply = match reply {
                    flow::Reply::Ok(data) => flow::Known::Ok(data),
                    flow::Reply::Err(error) => flow::Known::Err(error),
                    flow::Reply::Resolved(reply) => reply,
                    flow::Reply::Unknown => panic!("oracle is authoritative"),
                };
                (reply, next)
            }
            _ => panic!("unexpected node in source arithmetic grammar"),
        };
        match reply {
            flow::Known::Ok(data) => {
                input = data;
                match next {
                    Some(next) => node = next,
                    None => return Ok(input),
                };
                attempt = 1;
            }
            flow::Known::Err(error) => {
                let failure = flow::Failure::App(error.clone());
                if definition
                    .retry_rule(node, &failure)
                    .is_some_and(|(_, retry)| attempt <= retry.max_retries)
                {
                    attempt += 1;
                    continue;
                }
                if let Some((next, data)) = definition.catch(node, &input, &failure) {
                    node = next;
                    input = data;
                    attempt = 1;
                } else {
                    return Err(error);
                }
            }
        }
    }
}
fn check<W: Definition<Data = memory::Progress, Error = memory::Error>>(
    definition: W,
    case: &serde_json::Value,
    counts: Rc<RefCell<Counts>>,
) {
    for job in case["jobs"].as_array().unwrap() {
        *counts.borrow_mut() = Counts::default();
        let saved = &job["input"];
        let expected = &job["expected"];
        let input = memory::Input {
            id: saved["id"].as_u64().unwrap(),
            base: saved["base"].as_u64().unwrap(),
            fail: saved["fail"].as_bool().unwrap(),
            wake: 100,
        };
        let result = run(
            &definition,
            W::START,
            memory::Progress::Input(input.clone()),
            &counts,
            &mut 10000,
        );
        if expected["failed"] == true {
            assert_eq!(result, Err(memory::Error::Temporary));
        } else {
            let memory::Progress::Finished(output) = result.unwrap() else {
                panic!("finished carrier")
            };
            assert_eq!(output.id, input.id);
            assert_eq!(
                output.total,
                input.base + expected["delta"].as_u64().unwrap()
            );
        }
        let counts = counts.borrow();
        assert_eq!(counts.local, expected["local"].as_u64().unwrap());
        assert_eq!(counts.attempts, expected["attempts"].as_u64().unwrap());
        assert_eq!(counts.waits, expected["waits"].as_u64().unwrap());
    }
}
#[test]
fn original_seeded_programs_match_independent_source_oracles() {
    let corpus: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/fuzz/cases.json")).unwrap();
    macro_rules! check_seed {
        ($index:expr,$module:ident) => {{
            let case = &corpus["cases"][$index];
            let counts = Rc::new(RefCell::new(Counts::default()));
            let operations = operations::Operations {
                counts: counts.clone(),
                success: case["participant"] == "success",
            };
            check($module::Workflow::new(operations), case, counts);
        }};
    }
    check_seed!(0, seed1);
    check_seed!(1, seed2);
    check_seed!(2, seed3);
    check_seed!(3, seed4);
}
#[test]
fn seeded_artifacts_are_reproducible_and_origins_cover_every_node() {
    for (source, bindings, code) in [
        (
            include_str!("fixtures/fuzz/seed-1.takt.json"),
            include_str!("fixtures/fuzz/seed-1-bindings.json"),
            include_str!("fixtures/fuzz/seed-1.rs"),
        ),
        (
            include_str!("fixtures/fuzz/seed-2.takt.json"),
            include_str!("fixtures/fuzz/seed-2-bindings.json"),
            include_str!("fixtures/fuzz/seed-2.rs"),
        ),
        (
            include_str!("fixtures/fuzz/seed-3.takt.json"),
            include_str!("fixtures/fuzz/seed-3-bindings.json"),
            include_str!("fixtures/fuzz/seed-3.rs"),
        ),
        (
            include_str!("fixtures/fuzz/seed-4.takt.json"),
            include_str!("fixtures/fuzz/seed-4-bindings.json"),
            include_str!("fixtures/fuzz/seed-4.rs"),
        ),
    ] {
        let generated =
            cdk_rsx_takt_generator::generate(source, &serde_json::from_str(bindings).unwrap())
                .unwrap();
        assert_eq!(generated.code, code);
        let document: serde_json::Value = serde_json::from_str(source).unwrap();
        for node in document["States"].as_object().unwrap().keys() {
            let path = format!("/States/{node}");
            assert!(
                generated
                    .source_map
                    .iter()
                    .any(|line| line.path.starts_with(&path))
            );
        }
    }
}
