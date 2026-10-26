#!/usr/bin/env node
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {appendFile, mkdir, readFile, unlink, writeFile} from 'node:fs/promises';
import {dirname, join, resolve} from 'node:path';
import {performance} from 'node:perf_hooks';
import {parseArgs} from 'node:util';
import {fileURLToPath, pathToFileURL} from 'node:url';
import {gzipSync} from 'node:zlib';
import {createSession, traceCall, inspectCanister, Principal} from '../../bench/minima-graph/measurement.mjs';
import {encodeWireArgs, decodeWireResponse} from '../../cdk-rsx/ver1/tools/wire-client.mjs';
import {loadArtifact, sha} from './artifacts.mjs';
import {execution, profile, symbolize} from './profile.mjs';
import {queryExecution, queryProfile} from './radix-query-profile.mjs';
import {createProofOracle} from './radix-proof-oracle.mjs';
import {validateReply} from './schnorr-wire-vectors.mjs';
import {parameters, matrix, makeRadixCorpus, prepareCorpus, validateQuery, validateUpdate, rejectionCases, repeatedPublicYCase,
  PROVER_MODES, QUERY_RECORDS, ACCEPTED_RECORDS, WINDOWS, POPULATIONS} from './radix-vectors.mjs';

const HERE = dirname(fileURLToPath(import.meta.url));
const BASELINE = 'fresh_verify_schnorr';
export const VARIANTS = Object.freeze({current: Object.freeze({query: 'fresh_schnorr_radix_query', update: 'fresh_schnorr_radix_verify'}),
  fast: Object.freeze({query: 'fresh_schnorr_radix_fast_query', update: 'fresh_schnorr_radix_fast_verify'})});
const replacer = (_, value) => typeof value === 'bigint' ? value.toString() :
  value instanceof Uint8Array ? {base64: Buffer.from(value).toString('base64')} : value;
const save = (path, value) => writeFile(path, JSON.stringify(value, replacer, 2) + '\n', {flag: 'wx'});

export const HELP = `node crypto/bench/radix.mjs --artifact DIR --out NEW_DIR --pocket-ic EXACT_BINARY
  --population distinct|ten-shared|ten-groups|same-key  Exact signer multiplicity contract; default distinct
  --variant current|fast  Explicit endpoint pair; fast requires the candidate artifact
  --corpus PATH          Reuse the exact archived selected radix corpus; standard schnorr-wire supplies distinct only
  --seed TEXT            Default schnorr-wire-2026-10-25, used for a new 105-record corpus
  --samples 3            Primary, baseline, filter-only and selected-best sample count
  --primary 16,128,7     Initial digit width, challenge width and update MSM window
  --query-window 6      Optional query window for primary/selected/profile calls; screen keeps its cell window
  --provers columns,four-columns  Matched reference/default proof producers with identical proof bytes
  --screen 1            One sample for every b8/16/32,t128/160,W2..W8 cell; 0 disables screen
  --profiles 1          Matched reference/profile diagnostics for filter/query/update/baseline; 0 disables
  --profile-kinds update  Optional subset; default filter,query,update,baseline
  --symbolize auto|none|PATH
  --corpus-only          Archive/reverify the complete query population without a server
The query independently verifies 105 fresh P/R-hinted BIP340 records, rejects
five well-formed false equations, and returns 100 full records plus its proof.
Each update receives all 100 records and the proof. Backend 6 GLV W7 is the current
100-record update control with identical record bytes. Query/update costs stay separate.
Unique 29-byte synthetic query callers bypass the IC query cache with identical
argument bytes. PocketIC host elapsed times are diagnostic, not IC latency promises.\n`;

export function integerStats(values) {
  assert.ok(values.length);
  const numbers = values.map(BigInt), sorted = [...numbers].sort((a, b) => a < b ? -1 : a > b ? 1 : 0);
  const sum = numbers.reduce((a, b) => a + b, 0n);
  assert.ok(Number.isSafeInteger(Number(sum)));
  return {samples: numbers.length, sum: sum.toString(), mean: Number(sum) / numbers.length,
    median: sorted[Math.floor(sorted.length / 2)].toString(), min: sorted[0].toString(), max: sorted.at(-1).toString()};
}

export function summarizeCalls(calls) {
  return {whole: integerStats(calls.map(row => row.instructions)),
    body: integerStats(calls.map(row => row.reply.body_instructions)),
    pages: integerStats(calls.map(row => row.heapPageInstructions)),
    hostMillisDiagnostic: {samples: calls.length,
      mean: calls.reduce((sum, row) => sum + row.hostMillis, 0) / calls.length,
      min: Math.min(...calls.map(row => row.hostMillis)), max: Math.max(...calls.map(row => row.hostMillis))},
    requestBytes: calls[0].requestBytes, responseBytes: calls[0].responseBytes,
    workspaceBytes: calls[0].reply.workspace_bytes,
    ...(calls[0].reply.workspace_affines !== undefined ? {workspaceAffines: calls[0].reply.workspace_affines,
      workspaceEncodings: calls[0].reply.workspace_encodings, workspaceBuckets: calls[0].reply.workspace_buckets} : {}),
    ...(calls[0].reply.filter_instructions !== undefined ? {
      filter: integerStats(calls.map(row => row.reply.filter_instructions)),
      proof: integerStats(calls.map(row => row.reply.proof_instructions)),
      filterWorkspaceBytes: calls[0].reply.filter_workspace_bytes,
    } : {}),
    scope: 'Whole/body/page views overlap. No phase, control or page charge is subtracted.'};
}

export const PROFILE_KINDS = Object.freeze(['filter', 'query', 'update', 'baseline']);

export function parseProfileKinds(value) {
  const kinds = value.split(',');
  assert.ok(kinds.length && new Set(kinds).size === kinds.length && kinds.every(kind => PROFILE_KINDS.includes(kind)),
    'Profile kinds must be a nonempty unique subset of filter,query,update,baseline');
  return kinds;
}

export function queryParameters(updateParams, queryWindow, stage) {
  assert.ok(['primary', 'selected-best', 'screen'].includes(stage));
  if (queryWindow != null) assert.ok(WINDOWS.includes(queryWindow), 'Query window must be in 2..8');
  return parameters(updateParams.digitBits, updateParams.challengeBits,
    stage === 'screen' ? updateParams.windowBits : queryWindow ?? updateParams.windowBits);
}

export function requireSameUpdatePacket(actual, expected, reference) {
  assert.deepEqual(Buffer.from(actual), Buffer.from(expected), 'Offchain and query-backed update payloads must be byte-identical');
  assert.equal(actual.length, reference.requestBytes);
  assert.equal(sha(actual), reference.requestSha256);
  return {byteIdentical: true, requestBytes: actual.length, requestSha256: sha(actual),
    referenceLabel: reference.label};
}

export async function main(argv = process.argv.slice(2)) {
  const {values: opt} = parseArgs({args: argv, strict: true, options: {
    artifact: {type: 'string'}, out: {type: 'string'}, 'pocket-ic': {type: 'string'},
    corpus: {type: 'string'}, seed: {type: 'string', default: 'schnorr-wire-2026-10-25'},
    population: {type: 'string', default: 'distinct'},
    variant: {type: 'string', default: 'current'},
    samples: {type: 'string', default: '3'}, primary: {type: 'string', default: '16,128,7'},
    provers: {type: 'string', default: Object.keys(PROVER_MODES).join(',')}, screen: {type: 'string', default: '1'},
    profiles: {type: 'string', default: '1'}, symbolize: {type: 'string', default: 'auto'},
    'query-window': {type: 'string'}, 'profile-kinds': {type: 'string', default: PROFILE_KINDS.join(',')},
    'corpus-only': {type: 'boolean'}, help: {type: 'boolean'},
  }});
  if (opt.help) {console.log(HELP); return;}
  assert.ok(opt.out && (opt['corpus-only'] || opt.artifact && opt['pocket-ic']), HELP);
  assert.ok(POPULATIONS.includes(opt.population), 'Select an explicit supported population');
  assert.ok(Object.hasOwn(VARIANTS, opt.variant), 'Select current or fast endpoints');
  const {query: QUERY, update: UPDATE} = VARIANTS[opt.variant];
  const samples = Number(opt.samples);
  assert.ok(Number.isInteger(samples) && samples >= 1 && samples <= 16);
  assert.ok(['0', '1'].includes(opt.screen) && ['0', '1'].includes(opt.profiles));
  const primaryFields = opt.primary.split(',').map(Number); assert.equal(primaryFields.length, 3);
  const primary = parameters(...primaryFields);
  const queryWindow = opt['query-window'] === undefined ? null : Number(opt['query-window']);
  const primaryQueryParams = queryParameters(primary, queryWindow, 'primary');
  const profileKinds = parseProfileKinds(opt['profile-kinds']);
  const provers = opt.provers.split(',');
  assert.ok(provers.length && new Set(provers).size === provers.length && provers.every(name => Object.hasOwn(PROVER_MODES, name)));
  const output = resolve(opt.out); await mkdir(dirname(output), {recursive: true}); await mkdir(output);
  const rows = [], profiles = [], diagnostics = [], callHistory = [];
  let session, proofOracle;
  try {
    const generationStart = performance.now();
    const sourceBytes = opt.corpus ? await readFile(resolve(opt.corpus)) : null;
    const source = sourceBytes ? JSON.parse(sourceBytes) : makeRadixCorpus(opt.population, opt.seed);
    const population = prepareCorpus(source, opt.seed, opt.population);
    const clientGenerationAndVerificationMillis = performance.now() - generationStart;
    const oracleStart = performance.now();
    proofOracle = createProofOracle(population.accepted);
    for (const bits of opt.screen === '1' ? [8, 16, 32] : [primary.digitBits]) proofOracle.expectedProof(bits);
    const independentProofOracleMillis = performance.now() - oracleStart;
    const corpusBytes = Buffer.from(JSON.stringify(population.corpus, null, 2) + '\n');
    await writeFile(join(output, 'generated-corpus.json'), corpusBytes, {flag: 'wx'});
    await save(join(output, 'query-population.json'), {population: population.contract,
      records: population.incoming, expectedRejectedIndices: [100, 101, 102, 103, 104]});
    const sourceNames = ['radix.mjs', 'radix-vectors.mjs', 'radix-query-profile.mjs', 'radix-proof-oracle.mjs', 'schnorr-wire-vectors.mjs',
      'artifacts.mjs', 'profile.mjs', '../../bench/minima-graph/measurement.mjs', '../../bench/minima/measurement.mjs',
      '../../bench/minima/pic-http.mjs', '../../cdk-rsx/ver1/tools/wire-client.mjs',
      '../../tests/pocketic/node_modules/@noble/curves/package.json', '../../tests/pocketic/node_modules/@noble/curves/secp256k1.js',
      '../../tests/pocketic/node_modules/@noble/curves/abstract/weierstrass.js',
      '../../tests/pocketic/node_modules/@noble/curves/abstract/modular.js',
      '../../tests/pocketic/node_modules/@noble/curves/abstract/curve.js'];
    const sources = Object.fromEntries(await Promise.all(sourceNames.map(async name => {
      const path = resolve(HERE, name), bytes = await readFile(path);
      return [name, {path, bytes: bytes.length, sha256: sha(bytes)}];
    })));
    const noble = JSON.parse(await readFile(resolve(HERE, '../../tests/pocketic/node_modules/@noble/curves/package.json')));
    assert.equal(noble.version, '1.9.7');
    await save(join(output, 'host-receipt.json'), {argv, options: opt, node: process.version, openssl: process.versions.openssl, sources,
      corpusSha256: sha(corpusBytes), originalCorpusSha256: sourceBytes ? sha(sourceBytes) : null,
      population: population.contract,
      variant: opt.variant, endpoints: VARIANTS[opt.variant],
      clientGenerationAndVerificationMillis, independentProofOracleMillis,
      independentProofOracle: proofOracle.receipt(), queryRecords: 105, acceptedRecords: 100,
      clientWork: 'Noble BIP340 independently verifies all 105 valid source records and all 105 actual query verdicts. New and extension records use the existing deterministic Noble signer. Actual query records 100..104 change only message[0]. Existing corpus first 100 records retain their exact bytes.',
      queryCacheControl: 'Each physical query uses a distinct fixed-length 29-byte self-authenticating synthetic caller. IC query cache keys include caller. Arguments remain identical; exactly one actual completed query row is required.',
      latencyScope: 'Host elapsed time includes local PocketIC execution, transport and host response decoding. It is diagnostic and makes no real-time IC latency promise.'});
    await save(join(output, 'plan.json'), {population: population.contract, variant: opt.variant,
      endpoints: VARIANTS[opt.variant], primaryUpdateParams: primary, primaryQueryParams,
      queryWindowOverride: queryWindow, profileKinds, provers, samples, screen: opt.screen === '1' ? matrix() : [],
      matrixSamples: 1, selectedBestSamples: samples, baselineBackend: 6, baselineRecords: 100,
      offchainDirect: {samples: 1, freshSecondCanister: true, queryCalls: 0, proofSource: 'Independent host oracle'},
      selection: 'Lowest complete update instructions; choose the cheapest observed query producer with the same digit/challenge width and the selected query window. Query and update parameters and totals remain separate.',
      phaseScope: 'Body/filter/proof counters are raw overlapping subsets. All encoding, decoding, reply, temporary retirement and actual page fees remain in complete-call traces.'});
    if (opt['corpus-only']) {console.log(`PASS ${population.id}: query105/update100, accepted keys${population.contract.accepted.uniquePublicKeys}; ${output}`); return;}
    const artifact = await loadArtifact(opt.artifact); await save(join(output, 'artifact.json'), artifact.receipt);
    assert.ok(artifact.iface.methods.some(method => method.name === QUERY && method.mode === 'query'));
    assert.ok(artifact.iface.methods.some(method => method.name === UPDATE && method.mode === 'update'));
    session = await createSession({outputDir: output, binaryPath: resolve(opt['pocket-ic'])});
    const id = await session.pic.createCanister({cycles: 10_000_000_000_000_000n}), transport = gzipSync(artifact.wasm);
    await session.pic.installCode({canisterId: id, wasm: transport, arg: artifact.init});
    await save(join(output, 'installation.json'), {canonicalWasmSha256: artifact.receipt.wasmSha256,
      transportSha256: sha(transport), transportBytes: transport.length});
    const installed = await inspectCanister(session, id, {label: 'installed'});
    assert.equal(Buffer.from(installed.status.module_hash[0]).toString('hex'), sha(transport));
    await mkdir(join(output, 'wire'));
    await writeFile(join(output, 'rows.jsonl'), '', {flag: 'wx'});

    async function call(label, method, args, {profiling = false, measured = true, canisterId = id} = {}) {
      const query = method === QUERY, request = encodeWireArgs(artifact.iface, method, args);
      const sender = query ? Principal.selfAuthenticating(createHash('sha256').update(`radix-query-caller/${label}`).digest()) : Principal.anonymous();
      assert.equal(sender.toUint8Array().length, query ? 29 : 1);
      await writeFile(join(output, 'wire', `${label}.request.wire`), request, {flag: 'wx'});
      let response;
      const capture = await traceCall(session, {canisterId, label, expectedCalls: 1, profile: profiling,
        invoke: async () => {
          const requestArgs = {canisterId, method, sender, arg: request};
          response = query ? await session.pic.queryCall(requestArgs) : await session.pic.updateCall(requestArgs);
          return decodeWireResponse(artifact.iface, method, response);
        }});
      // Outside both the complete guest trace and local invocation latency.
      // Every successful proof reply is checked against independent Noble
      // columns for the exact fixed accepted statement, including profiles.
      const oracleCheck = query && capture.value.ok && !capture.value.filter_only ?
        proofOracle.assertProof(capture.value.proof, capture.value.digit_bits) : null;
      const turn = query ? queryExecution(capture, method, artifact.receipt.wasmSha256) : execution(capture, method);
      assert.equal(turn.module_hash, artifact.receipt.wasmSha256);
      await writeFile(join(output, 'wire', `${label}.response.wire`), response, {flag: 'wx'});
      const value = {label, canisterId: canisterId.toText(), method, measured, mode: query ? 'query' : 'update', sender: sender.toText(),
        reply: capture.value, requestBytes: request.length, requestSha256: sha(request),
        requestPath: join('wire', `${label}.request.wire`), responseBytes: response.length,
        responseSha256: sha(response), responsePath: join('wire', `${label}.response.wire`),
        instructions: turn.instructions, heapPageInstructions: turn.page_access_instructions,
        hostMillis: capture.hostMillis, cycleDebit: capture.metadata.cycleDebit,
        independentProofOracle: oracleCheck,
        executionAccounting: turn.executionAccounting, attempt: turn.attempt,
        disposition: turn.disposition, tracePath: capture.tracePath};
      callHistory.push({label, canisterId: value.canisterId, method, mode: value.mode});
      return {raw: capture, value};
    }
    const primer = await call('unmeasured-primer-noop', 'noop', [], {measured: false});
    assert.equal(primer.value.reply, null);
    await save(join(output, 'primer.json'), {...primer.value, excludedFromSampleStatistics: true, noCryptoPreparation: true});
    const queryArgs = (params, proverMode, filterOnly = false, incoming = population.incoming) => [incoming, params.digitBits,
      params.challengeBits, params.windowBits, filterOnly, proverMode];
    const updateArgs = (accepted, proof, params) => [accepted, proof, params.digitBits, params.challengeBits, params.windowBits];
    const baselineArgs = [population.accepted, 6, false];
    const addRow = async row => {const result = {populationId: population.id, ...row}; rows.push(result);
      await appendFile(join(output, 'rows.jsonl'), JSON.stringify(result, replacer) + '\n');};

    const filterCalls = [], baselineCalls = [];
    for (let sample = 0; sample < samples; sample++) {
      const filtered = await call(`filter-s${sample}`, QUERY, queryArgs(primaryQueryParams, 0, true));
      validateQuery(filtered.value.reply, population.accepted, primaryQueryParams, {filterOnly: true});
      filterCalls.push(filtered.value);
      await addRow({stage: 'filter-only', sample, queryParams: primaryQueryParams, query: filtered.value});
      const baseline = await call(`baseline-s${sample}`, BASELINE, baselineArgs);
      validateReply(baseline.value.reply, 100, 'valid', 6, 'public-and-nonce-y');
      baselineCalls.push(baseline.value);
      await addRow({stage: 'current-control', sample, backend: 6, update: baseline.value});
    }

    async function paired(stage, cell, sample, modes = provers) {
      const queryParams = queryParameters(cell, queryWindow, stage);
      const label = `${stage}-b${cell.digitBits}-t${cell.challengeBits}-qw${queryParams.windowBits}-uw${cell.windowBits}-s${sample}`;
      const queries = [];
      for (const name of modes) {
        const producer = PROVER_MODES[name];
        const captured = await call(`${label}-${name}`, QUERY, queryArgs(queryParams, producer));
        validateQuery(captured.value.reply, population.accepted, queryParams, {proverMode: producer});
        if (queries.length) assert.deepEqual(captured.value.reply.proof, queries[0].reply.proof,
          'All producers must return identical canonical proof bytes');
        queries.push({...captured.value, prover: name});
      }
      const first = queries[0], update = await call(`${label}-update`, UPDATE,
        updateArgs(first.reply.accepted, first.reply.proof, cell));
      validateUpdate(update.value.reply, cell);
      const row = {stage, sample, queryParams, updateParams: cell, queries, update: update.value,
        updateSharedByProducers: queries.length > 1,
        note: 'All query producers return the same exact update arguments. Query and update windows are execution choices; one separately measured update validates those bytes.'};
      await addRow(row);
      console.log(`${population.id} ${stage} b${cell.digitBits}/t${cell.challengeBits}/queryW${queryParams.windowBits}/updateW${cell.windowBits}: ` +
        queries.map(query => `${query.prover} query${query.instructions}`).join(' ') + ` update${row.update.instructions} proof${first.reply.proof_bytes}B`);
      return row;
    }

    const primaryRows = [];
    for (let sample = 0; sample < samples; sample++) primaryRows.push(await paired('primary', primary, sample));
    const screenRows = [];
    if (opt.screen === '1') for (const cell of matrix()) screenRows.push(await paired('screen', cell, 0));
    const choices = screenRows.length ? screenRows : primaryRows;
    const selected = [...choices].sort((left, right) => {
      const a = BigInt(left.update.instructions), b = BigInt(right.update.instructions);
      return a < b ? -1 : a > b ? 1 : 0;
    })[0];
    const selectedQueryParams = queryParameters(selected.updateParams, queryWindow, 'selected-best');
    const queryCandidates = [...primaryRows, ...screenRows].filter(row =>
      row.queryParams.digitBits === selectedQueryParams.digitBits &&
      row.queryParams.challengeBits === selectedQueryParams.challengeBits &&
      row.queryParams.windowBits === selectedQueryParams.windowBits).flatMap(row => row.queries);
    assert.ok(queryCandidates.length, 'The selected query window must have an observed producer candidate');
    const bestProver = [...queryCandidates].sort((left, right) => {
      const a = BigInt(left.instructions), b = BigInt(right.instructions); return a < b ? -1 : a > b ? 1 : 0;
    })[0].prover;
    const bestRows = [];
    for (let sample = 0; sample < samples; sample++) bestRows.push(await paired('selected-best', selected.updateParams, sample, [bestProver]));
    const best = bestRows.at(-1), bestQuery = best.queries[0];

    // This installation has never received a query. Its only preliminary guest
    // call is noop; the full packet is constructed from the host population and
    // the independent oracle, without reading records/proof from a query reply.
    const directId = await session.pic.createCanister({cycles: 10_000_000_000_000_000n});
    assert.notEqual(directId.toText(), id.toText());
    await session.pic.installCode({canisterId: directId, wasm: transport, arg: artifact.init});
    const directInstalled = await inspectCanister(session, directId, {label: 'offchain-installed'});
    assert.equal(Buffer.from(directInstalled.status.module_hash[0]).toString('hex'), sha(transport));
    const directPrimer = await call('offchain-unmeasured-primer-noop', 'noop', [], {measured: false, canisterId: directId});
    assert.equal(directPrimer.value.reply, null);
    const directArgs = updateArgs(population.accepted, proofOracle.expectedProof(best.updateParams.digitBits), best.updateParams);
    const directPacket = encodeWireArgs(artifact.iface, UPDATE, directArgs);
    const latestQueryBackedPacket = await readFile(join(output, best.update.requestPath));
    const packetEquivalence = requireSameUpdatePacket(directPacket, latestQueryBackedPacket, best.update);
    const direct = await call('offchain-direct-update', UPDATE, directArgs, {canisterId: directId});
    validateUpdate(direct.value.reply, best.updateParams);
    assert.equal(direct.value.reply.logical_operations, 100);
    assert.equal(direct.value.requestSha256, packetEquivalence.requestSha256);
    assert.ok(direct.raw.trace.executions.every(row => !row.api_type.toLowerCase().includes('query')));
    const directHistory = callHistory.filter(row => row.canisterId === directId.toText());
    assert.deepEqual(directHistory.map(row => row.method), ['noop', UPDATE]);
    assert.ok(directHistory.every(row => row.mode === 'update'));
    const directFinished = await inspectCanister(session, directId, {label: 'offchain-finished'});
    const directUpdate = {...summarizeCalls([direct.value]), canisterId: directId.toText(),
      proofSource: 'Independent host oracle; full records come from the host population',
      proofSha256: sha(directArgs[1]), proofBytes: directArgs[1].length,
      queryCalls: 0, queryExecutions: 0, noPriorQuery: true, packetEquivalence,
      referenceUpdateLabel: best.update.label, referenceUpdateInstructions: best.update.instructions,
      wholeInstructionDelta: BigInt(direct.value.instructions) - BigInt(best.update.instructions),
      wholeInstructionRatio: Number(BigInt(direct.value.instructions)) / Number(BigInt(best.update.instructions))};
    await addRow({stage: 'offchain-direct', updateParams: best.updateParams, update: direct.value, noPriorQuery: true,
      proofSource: directUpdate.proofSource, packetEquivalence});
    await save(join(output, 'offchain-direct-update.json'), {status: 'PASS', canonicalWasmSha256: artifact.receipt.wasmSha256,
      population: population.contract, variant: opt.variant, endpoints: VARIANTS[opt.variant],
      transportSha256: sha(transport), canisterId: directId.toText(), primaryCanisterId: id.toText(),
      updateParams: best.updateParams, proofSource: directUpdate.proofSource,
      proofSha256: directUpdate.proofSha256, proofBytes: directUpdate.proofBytes,
      queryCalls: 0, queryExecutions: 0, noPriorQuery: true, callHistory: directHistory,
      primer: {...directPrimer.value, excludedFromSampleStatistics: true, noCryptoPreparation: true},
      packetEquivalence, update: direct.value, summary: directUpdate,
      installedInspection: directInstalled, finishedInspection: directFinished,
      scope: 'Fresh second installation, one unmeasured noop then one complete update. Proof production occurs entirely on the host outside every IC timing window. The owned session tears down both canisters.'});
    for (const scenario of rejectionCases(bestQuery.reply.accepted, bestQuery.reply.proof, population.incoming)) {
      const rejected = await call(`reject-${scenario.id}`, UPDATE, updateArgs(scenario.records, scenario.proof, best.updateParams));
      validateUpdate(rejected.value.reply, best.updateParams, {valid: false});
      diagnostics.push({scenario: scenario.id, ...rejected.value});
    }
    const repeatedHint = repeatedPublicYCase(population.accepted, population.incoming);
    if (repeatedHint) {
      // A later occurrence must validate its own supplied Y even when the key
      // has already appeared. The wrong Y is canonical/even, from another key.
      const rejected = await call('reject-repeated-key-public-y', UPDATE,
        updateArgs(repeatedHint.accepted, bestQuery.reply.proof, best.updateParams));
      validateUpdate(rejected.value.reply, best.updateParams, {valid: false});
      diagnostics.push({scenario: 'repeated-key-public-y', affectedRecord: repeatedHint.index,
        firstMatchingRecord: repeatedHint.firstIndex, ...rejected.value});
      const filtered = await call('filter-repeated-key-public-y', QUERY,
        queryArgs(best.queryParams, 0, true, repeatedHint.incoming));
      validateQuery(filtered.value.reply, repeatedHint.expectedAccepted, best.queryParams, {filterOnly: true,
        rejectedIndices: repeatedHint.rejectedIndices, itemErrors: repeatedHint.itemErrors});
      diagnostics.push({scenario: 'repeated-key-public-y-filter', affectedRecord: repeatedHint.index,
        firstMatchingRecord: repeatedHint.firstIndex, ...filtered.value});
    }

    if (opt.profiles === '1') {
      const specs = [
        {id: 'filter', method: QUERY, queryParams: best.queryParams, args: queryArgs(best.queryParams, 0, true), check: reply => validateQuery(reply, population.accepted, best.queryParams, {filterOnly: true})},
        {id: 'query', method: QUERY, queryParams: best.queryParams, args: queryArgs(best.queryParams, PROVER_MODES[bestProver]), check: reply => validateQuery(reply, population.accepted, best.queryParams, {proverMode: PROVER_MODES[bestProver]})},
        {id: 'update', method: UPDATE, updateParams: best.updateParams, args: updateArgs(bestQuery.reply.accepted, bestQuery.reply.proof, best.updateParams), check: reply => validateUpdate(reply, best.updateParams)},
        {id: 'baseline', method: BASELINE, args: baselineArgs, check: reply => validateReply(reply, 100, 'valid', 6, 'public-and-nonce-y')},
      ];
      for (const spec of specs.filter(spec => profileKinds.includes(spec.id))) {
        const reference = await call(`profile-${spec.id}-reference`, spec.method, spec.args, {measured: false});
        const captured = await call(`profile-${spec.id}-captured`, spec.method, spec.args, {profiling: true, measured: false});
        spec.check(reference.value.reply); spec.check(captured.value.reply);
        if (spec.method === QUERY) {
          assert.deepEqual(reference.value.reply.proof, captured.value.reply.proof);
          assert.deepEqual(reference.value.reply.rejected_indices, captured.value.reply.rejected_indices);
        } else assert.deepEqual(reference.value.reply.verified, captured.value.reply.verified);
        profiles.push({kind: spec.id, queryParams: spec.queryParams ?? null, updateParams: spec.updateParams ?? null,
          reference: reference.value, captured: captured.value,
          profile: spec.method === QUERY ? queryProfile(captured.raw, QUERY, artifact.receipt.wasmSha256) : profile(captured.raw),
          source: await symbolize(artifact, captured.raw.tracePath, join(output, `source-${spec.id}.json`), opt.symbolize),
          observerInstructionDelta: BigInt(captured.value.instructions) - BigInt(reference.value.instructions)});
      }
    }
    await inspectCanister(session, id, {label: 'finished'});
    const oracleReceipt = {...proofOracle.receipt(), population: population.contract, canonicalWasmSha256: artifact.receipt.wasmSha256,
      serverBinarySha256: session.receipt.binarySha256,
      hostOracleModuleSha256: sources['radix-proof-oracle.mjs'].sha256,
      hostRunnerModuleSha256: sources['radix.mjs'].sha256};
    await save(join(output, 'proof-oracle.json'), oracleReceipt);
    const baselineSummary = summarizeCalls(baselineCalls), bestSummary = summarizeCalls(bestRows.map(row => row.update));
    const querySummaries = entries => Object.fromEntries(provers.filter(name => entries.some(row => row.queries.some(query => query.prover === name)))
      .map(name => [name, summarizeCalls(entries.flatMap(row => row.queries.filter(query => query.prover === name)))]));
    const summary = {status: 'PASS', population: population.contract, variant: opt.variant, endpoints: VARIANTS[opt.variant],
      corpusSha256: sha(corpusBytes), primaryUpdateParams: primary, primaryQueryParams,
      selectedUpdateParams: best.updateParams, selectedQueryParams: best.queryParams,
      selectedProver: bestProver, physicalQueryRecords: 105, acceptedRecords: 100,
      filterOnly: summarizeCalls(filterCalls), baseline: baselineSummary,
      primary: {queries: querySummaries(primaryRows), update: summarizeCalls(primaryRows.map(row => row.update))},
      selectedBest: {queries: querySummaries(bestRows), update: bestSummary}, directUpdate,
      screen: screenRows.map(row => ({queryParams: row.queryParams, updateParams: row.updateParams,
        queries: row.queries.map(query => ({prover: query.prover,
        instructions: query.instructions, bodyInstructions: query.reply.body_instructions,
        filterInstructions: query.reply.filter_instructions, proofInstructions: query.reply.proof_instructions,
        workspaceBytes: query.reply.workspace_bytes, workspaceAffines: query.reply.workspace_affines,
        workspaceEncodings: query.reply.workspace_encodings, hostMillisDiagnostic: query.hostMillis})),
        updateInstructions: row.update.instructions, updateBodyInstructions: row.update.reply.body_instructions,
        proofBytes: row.queries[0].reply.proof_bytes})),
      completeUpdateMedianRatio: Number(BigInt(bestSummary.whole.median)) / Number(BigInt(baselineSummary.whole.median)),
      proofBytes: bestQuery.reply.proof_bytes, independentProofOracle: oracleReceipt,
      rejectionChecks: diagnostics.filter(row => row.method === UPDATE).map(row => ({scenario: row.scenario,
        affectedRecord: row.affectedRecord ?? null, ok: row.reply.ok, verified: row.reply.verified, error: row.reply.error})),
      queryDiagnostics: diagnostics.filter(row => row.method === QUERY).map(row => ({scenario: row.scenario,
        affectedRecord: row.affectedRecord, individualChecks: row.reply.individual_checks,
        acceptedRecords: row.reply.accepted.length, rejectedIndices: row.reply.rejected_indices, itemErrors: row.reply.item_errors})),
      scope: 'Query and replicated update instructions are distinct complete calls. Whole/body/page and filter/proof counters overlap; no costs are subtracted. Host timing is a local PocketIC diagnostic. The radix certificate is an experimental Fiat-Shamir batch check, not independently audited proof security.'};
    await save(join(output, 'summary.json'), summary);
    await save(join(output, 'profiles.json'), profiles);
    await save(join(output, 'results.json'), {status: 'PASS', summary, rows, diagnostics, profiles});
    console.log(`PASS ${population.id} query105/update100: baseline${baselineSummary.whole.median}, selected update${bestSummary.whole.median}; ${output}`);
  } catch (error) {
    await save(join(output, 'failure.json'), {error: String(error.stack ?? error), rows, diagnostics, profiles,
      independentProofOracle: proofOracle?.receipt() ?? null});
    throw error;
  } finally {
    if (session) {
      await session.shutdown();
      const stopped = JSON.parse(await readFile(join(output, 'session/shutdown.json'))), binary = join(output, 'session/pocket-ic');
      if (stopped.exitCode === 0 && sha(await readFile(binary)) === session.receipt.binarySha256) {
        await unlink(binary); await save(join(output, 'session/closed-binary-removal.json'), {sha256: session.receipt.binarySha256, reason: 'Owned server stopped; redundant executable removed'});
      }
    }
  }
}

if (process.argv[1] && pathToFileURL(resolve(process.argv[1])).href === import.meta.url) {
  main().catch(error => {console.error(error.stack ?? error); process.exitCode = 1;});
}
