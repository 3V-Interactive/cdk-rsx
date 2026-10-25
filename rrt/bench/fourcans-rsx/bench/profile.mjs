import assert from 'node:assert/strict';

// Consume replica counters, not message-completion RTS samples. Thread indices
// are scheduler partitions and can move between native worker threads.
export function summarizeProfile(capture, arrivalRounds, expectedRounds) {
  if (!capture) return null;
  assert.ok(Number.isSafeInteger(expectedRounds) && expectedRounds >= 0, 'Measured round count is required');
  assert.equal(capture.rounds.length, expectedRounds, 'Capture must contain every measured round');
  assert.equal(capture.initial.schema_version, 1);
  const configs = capture.initial.subnets.map(({subnet_id, subnet_type, config}) => ({subnet_id, subnet_type, config}));
  const subnetIds = configs.map(c => c.subnet_id).sort();
  assert.ok(subnetIds.length > 0 && new Set(subnetIds).size === subnetIds.length, 'Initial subnets must be nonempty and unique');
  const previous = new Map(capture.initial.subnets.map(s => [s.subnet_id, s.last_round?.round ?? null]));
  const rows = capture.rounds.flatMap(({round, profile}, index) => {
    assert.equal(round, index + 1, 'Capture labels must follow every measured tick');
    assert.equal(profile.schema_version, 1);
    assert.equal(profile.source_commit, capture.initial.source_commit);
    assert.deepEqual(profile.subnets.map(s => s.subnet_id).sort(), subnetIds, 'Every round must contain the same unique subnets');
    return profile.subnets.map(subnet => {
      const saved = configs.find(c => c.subnet_id === subnet.subnet_id);
      assert.ok(saved, 'Profiling subnet must exist at the start of measurement');
      assert.deepEqual(subnet.config, saved.config, 'Scheduler limits must stay fixed during a run');
      const value = subnet.last_round;
      assert.ok(value && Number.isSafeInteger(value.round) && value.round >= 0, 'Replica round must be present');
      const prior = previous.get(subnet.subnet_id);
      if (prior !== null) assert.equal(value.round, prior + 1, 'Each tick must advance exactly one replica round');
      previous.set(subnet.subnet_id, value.round);
      const sum = field => value.threads.reduce((n, thread) => n + thread[field], 0);
      for (const field of ['wasm_instructions', 'charged_instructions', 'slices', 'messages']) {
        assert.equal(sum(field), value[field], `Replica thread totals must agree: ${field}`);
      }
      const critical = value.iterations.reduce((n, iteration) => n + iteration.max_thread_charged_instructions, 0);
      const slots = value.iterations.flatMap(iteration => iteration.threads);
      const assigned = new Set(slots.flatMap(thread => thread.assigned_canister_ids));
      const unassignedRateLimited = value.rate_limited_canisters.filter(id =>
        value.runnable_canisters.includes(id) && !assigned.has(id)).length;
      const heapThreshold = saved.config.max_heap_delta_per_iteration;
      assert.equal(value.critical_path_charged_instructions, critical + value.finalization_instructions);
      return {round, subnet: subnet.subnet_id, cores: saved.config.scheduler_cores,
        declared: saved.config.max_instructions_per_round, initial: value.initial_instruction_budget,
        value, slots, critical, unassignedRateLimited, heapThreshold};
    });
  });
  function summarize(selected) {
    if (!selected.length) return null;
    const total = get => selected.reduce((n, row) => n + get(row), 0);
    const stopReasons = {};
    const threadTotals = new Map();
    for (const row of selected) {
      const reason = row.value.stop_reason;
      stopReasons[reason] = (stopReasons[reason] ?? 0) + 1;
      for (const thread of row.value.threads) {
        const key = `${row.subnet}/${thread.thread_index}`;
        const saved = threadTotals.get(key) ?? {subnet: row.subnet, thread: thread.thread_index,
          wasmInstructions: 0, chargedInstructions: 0, messages: 0, slices: 0};
        saved.wasmInstructions += thread.wasm_instructions;
        saved.chargedInstructions += thread.charged_instructions;
        saved.messages += thread.messages;
        saved.slices += thread.slices;
        threadTotals.set(key, saved);
      }
    }
    const wasm = total(row => row.value.wasm_instructions);
    const charged = total(row => row.value.charged_instructions);
    const balancedCapacity = total(row => row.cores * row.critical);
    const declaredCapacity = total(row => row.cores * row.declared);
    return {firstRound: selected[0].round, lastRound: selected.at(-1).round,
      subnetRounds: selected.length, wasmInstructions: wasm, chargedInstructions: charged,
      meanWasmPerSubnetRound: wasm / selected.length, meanChargedPerSubnetRound: charged / selected.length,
      declaredCapacity, chargedFractionOfDeclaredCapacity: charged / declaredCapacity,
      // 100% means every partition did as much charged work as the busiest
      // partition in each iteration. It is not host CPU utilization.
      partitionBalance: balancedCapacity ? charged / balancedCapacity : null,
      balancingGapInstructions: balancedCapacity - charged,
      finalizationInstructions: total(row => row.value.finalization_instructions),
      subnetInstructionBudgetConsumed: total(row => row.value.subnet_instruction_budget_consumed),
      messages: total(row => row.value.messages), slices: total(row => row.value.slices),
      iterations: total(row => row.value.iterations.length),
      busyThreadIterations: total(row => row.slots.filter(thread => thread.slices > 0).length),
      threadIterations: total(row => row.slots.length),
      instructionExhaustedThreadIterations: total(row => row.slots.filter(thread => thread.instruction_budget_exhausted).length),
      heapExhaustedThreadIterations: total(row => row.slots.filter(thread => thread.heap_delta_exhausted).length),
      roundsWithRunnableWork: selected.filter(row => row.value.runnable_canisters.length).length,
      roundsWithPausedExecutions: selected.filter(row => row.value.paused_execution_canisters.length).length,
      roundsWithRateLimitedCanisters: selected.filter(row => row.value.rate_limited_canisters.length).length,
      roundsWithUnassignedRunnableRateLimitedCanisters: selected.filter(row => row.unassignedRateLimited > 0).length,
      unassignedRunnableRateLimitedCanisterRounds: total(row => row.unassignedRateLimited),
      // Despite the configuration name, this source checks cumulative round
      // heap delta. The instruction-budget stop takes precedence in its label.
      roundsAtHeapThreshold: selected.filter(row => row.value.heap_delta >= row.heapThreshold).length,
      roundsWithIterationAtHeapThreshold: selected.filter(row => row.value.iterations.some(iteration =>
        iteration.threads.reduce((n, thread) => n + thread.heap_delta, 0) >= row.heapThreshold)).length,
      heapDeltaBytes: total(row => row.value.heap_delta),
      stopReasons, threads: [...threadTotals.values()]};
  }
  const warmupRounds = Math.min(20, Math.floor(arrivalRounds / 5));
  return {configs, all: summarize(rows), arrivals: summarize(rows.filter(row => row.round <= arrivalRounds)),
    steadyArrivals: summarize(rows.filter(row => row.round > warmupRounds && row.round <= arrivalRounds)),
    drain: summarize(rows.filter(row => row.round > arrivalRounds))};
}

export function profileReport(runs) {
  const measured = runs.filter(run => run.replica);
  if (!measured.length) return [];
  const first = measured[0];
  return [
    '## Replica scheduler measurements', '',
    ...first.replica.configs.map(({subnet_type, config: c}) =>
      `${subnet_type}: ${c.scheduler_cores} execution partitions, ${(c.max_instructions_per_round / 1e9).toFixed(1)}B declared instructions/partition/round, ${(c.reserved_headroom / 1e9).toFixed(1)}B reserved headroom, ${c.initial_per_thread_budget.toLocaleString('en-US')} starting instruction counter, ${(c.max_instructions_per_slice / 1e9).toFixed(1)}B slice limit.`), '',
    '| Offered ingress/s | Batch items | Execution/subnet round (B) | Charged/subnet round (B) | Partition balance | Rounds ending with runnable work | Stop reasons |',
    '| ---: | ---: | ---: | ---: | ---: | ---: | --- |',
    ...measured.map(run => {const p = run.replica.all; return `| ${run.ingressPerSecond ?? 'burst'} | ${run.batchItems} | ${(p.meanWasmPerSubnetRound / 1e9).toFixed(2)} | ${(p.meanChargedPerSubnetRound / 1e9).toFixed(2)} | ${p.partitionBalance === null ? '—' : (p.partitionBalance * 100).toFixed(1) + '%'} | ${p.roundsWithRunnableWork}/${p.subnetRounds} | ${Object.entries(p.stopReasons).map(([key, count]) => `${key}: ${count}`).join('; ')} |`}), '',
    'Execution counters include paused/trapped slices, runtime/GC and post-return dirty-page charges in their executing round. Charged counters additionally include native execution/canister scheduling overhead. Partition balance compares each iteration with all partitions doing as much work as its busiest partition; it is not CPU utilization or percent of the declared ceiling. The round counter is reduced by the busiest partition, with reserved headroom allowing a final slice to exceed the starting counter. An instruction stop takes precedence in the label even when the heap threshold was also reached. Full per-iteration data and arrival/drain summaries are retained in JSON.', '',
  ];
}
