use map_bench_protocol::search::{checksum_step, Operation as SearchOperation, Output, Request, Sample as SearchSample, MAX_ITEMS};

#[ic_cdk::update]
fn search(request: Request) -> SearchSample {
    assert!(request.limit <= MAX_ITEMS);
    let begin = ic_cdk::api::instruction_counter();
    let (output, inner) = MAP.with(|map| {
        let map = map.borrow();
        let start = ic_cdk::api::instruction_counter();
        let mut output = Output::default();
        match request.operation {
            SearchOperation::Entries => {
                output.entries = Vec::with_capacity(request.limit as usize);
                for entry in map.range(request.lower..).take(request.limit as usize) {
                    let key = *entry.key();
                    let value = entry.value();
                    output.examined += 1;
                    output.checksum = checksum_step(checksum_step(output.checksum, key), value);
                    output.entries.push((key, value));
                }
            }
            SearchOperation::Keys => {
                output.keys = Vec::with_capacity(request.limit as usize);
                for key in map.keys_range(request.lower..).take(request.limit as usize) {
                    output.examined += 1;
                    output.checksum = checksum_step(output.checksum, key);
                    output.keys.push(key);
                }
            }
            SearchOperation::Find => {
                for entry in map.iter() {
                    output.examined += 1;
                    if Some(*entry.key()) == request.target {
                        let key = *entry.key();
                        let value = entry.value();
                        output.checksum = checksum_step(checksum_step(0, key), value);
                        output.found = Some((key, value));
                        break;
                    }
                }
            }
        }
        (output, ic_cdk::api::instruction_counter() - start)
    });
    SearchSample {
        instructions: ic_cdk::api::instruction_counter() - begin,
        loop_instructions: inner,
        output,
    }
}
