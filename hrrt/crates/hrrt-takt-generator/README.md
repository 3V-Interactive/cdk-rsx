# HRRT Takt generator

Generates typed heap workflow definitions from the unchanged Format-1 JSON source
and Rust target bindings. Generated engines own ordinary heap execution data;
no persistence memory, migration adapter or historical queue decoder is emitted.
Reactor requests/replies, child coordination and public application calls use
bounded Wire. See the [Wire guide](https://github.com/Neutrinomic/cdk-rsx/blob/61b7045a1c006b9b92daafe008c73e30ba69786e/docs/wire.md).

The source language's reserved-name validation and copied schema/corpus still
mention `TaktCandidX`; that rejected identifier is not a codec dependency or reader.
Admission bounds are truthful arithmetic sizes, not an encoding pass. See
[recorded benchmarks](../../../research/benchmarks/README.md) for artifact and workload scope.
