#[cdk_rsx::update]
fn api_measure(
    request: map_bench_protocol::api::Request,
    read: bool,
) -> map_bench_protocol::api::Measurement {
    assert!(
        request.keys.len() <= 4096 && request.bytes.len() <= 262144 && request.ids.len() <= 4096
    );
    let mut inner = 0;
    let begin = cdk_rsx::api::instruction_counter();
    let output = if read {
        root::read(|app| {
            let start = cdk_rsx::api::instruction_counter();
            let output = app.api_read(&request)?;
            inner = cdk_rsx::api::instruction_counter() - start;
            Ok(output)
        })
    } else {
        root::with(|app| {
            let start = cdk_rsx::api::instruction_counter();
            let output = app.api_write(&request)?;
            inner = cdk_rsx::api::instruction_counter() - start;
            Ok(output)
        })
    };
    map_bench_protocol::api::Measurement {
        instructions: cdk_rsx::api::instruction_counter() - begin,
        loop_instructions: inner,
        output,
    }
}
#[cdk_rsx::query]
fn api_check(request: map_bench_protocol::api::Request) -> map_bench_protocol::api::Output {
    root::read(|app| app.api_read(&request))
}

/// Diagnostic wrapper: same application operation and timer boundaries as
/// api_measure; fixed collectors are prepared outside the body timer.
#[cdk_rsx::update]
fn profile_measure(
    request: map_bench_protocol::api::Request,
    read: bool,
) -> (map_bench_protocol::api::Measurement, String) {
    use cdk_rsx_store::profile::{self, Phase, Span};
    use cdk_rsx_store::profile_memory;
    assert!(
        request.keys.len() <= 4096 && request.bytes.len() <= 262144 && request.ids.len() <= 4096
    );
    profile::prepare();
    profile_memory::prepare();
    profile::start();
    profile_memory::start();
    let mut inner = 0;
    let begin = cdk_rsx::api::instruction_counter();
    let output = {
        let _body = Span::enter(Phase::EndpointBody);
        if read {
            root::read(|app| {
                let start = cdk_rsx::api::instruction_counter();
                let operation = Span::enter(Phase::Operation);
                let output = if request.operation == "__empty" {
                    map_bench_protocol::api::Output::default()
                } else {
                    app.api_read(&request)?
                };
                drop(operation);
                inner = cdk_rsx::api::instruction_counter() - start;
                Ok(output)
            })
        } else {
            root::with(|app| {
                let start = cdk_rsx::api::instruction_counter();
                let operation = Span::enter(Phase::Operation);
                let output = if request.operation == "__empty" {
                    map_bench_protocol::api::Output::default()
                } else {
                    app.api_write(&request)?
                };
                drop(operation);
                inner = cdk_rsx::api::instruction_counter() - start;
                Ok(output)
            })
        }
    };
    let result = map_bench_protocol::api::Measurement {
        instructions: cdk_rsx::api::instruction_counter() - begin,
        loop_instructions: inner,
        output,
    };
    profile_memory::stop();
    let snapshot = profile::finish();
    let trace = profile_memory::snapshot();
    (result, profile::snapshot_json(snapshot, trace))
}
