# HRRT Takt generator

Generates typed heap workflow definitions from the unchanged Format-1 JSON source
and Rust target bindings. Generated engines own ordinary heap execution data;
no persistence memory, migration adapter or historical queue decoder is emitted.
Reactor requests/replies, child coordination and public application calls use
bounded Wire. See the [Wire guide](https://github.com/Neutrinomic/cdk-rsx/blob/757bf506bb84c6487d6b367d56bb7f7bed96aea3/docs/wire.md).

The source language's reserved-name validation and copied schema/corpus still
mention `TaktCandidX`; that rejected identifier is not a codec dependency or reader.
Admission bounds are truthful arithmetic sizes, not an encoding pass. See
[recorded benchmarks](../../../research/benchmarks/README.md) for artifact and workload scope.
