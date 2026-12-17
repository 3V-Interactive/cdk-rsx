import graphAssert from 'node:assert/strict';

// Snapshot coordinates immediately. A selector may reuse its scratch
// vector on the next read. Never coerce floats, booleans or missing keys.
function coordinates(values, allowEmpty = false) {
  graphAssert.ok(Array.isArray(values) && (allowEmpty || values.length), 'expected a graph vector');
  return Array.from(values, value => {
    graphAssert.ok(Number.isInteger(value) && value >= -2147483648 && value <= 2147483647,
      'expected an i32 graph coordinate');
    return value;
  });
}

// The app supplies selectors, inputs and reply mapping. The runner owns
// the order of observation, recording and fresh installation.
function graphObserver(calls, report) {
  let started = false;
  return async ({actions, project, step}) => {
    // PASS describes the test scenario. Only model compare can check these
    // observations against the model and publish a comparison verdict.
    report.phase = 'observation';
    report.comparison = 'not-run';
    graphAssert.ok(!started && Array.isArray(actions) && actions.length, 'expected one nonempty path');
    started = true;
    graphAssert.ok(!calls.updates && !calls.pending, 'the graph must start at installation');
    const read = async () => {
      const {queries, updates} = calls;
      const state = coordinates(await project());
      graphAssert.ok(calls.queries > queries && calls.updates === updates && !calls.pending,
        'project must read the installed state using generated queries only');
      return state;
    };
    const labels = actions.map(action => Object.freeze(coordinates(action)));
    const initial = await read();
    const steps = [];
    for (const action of labels) {
      const {updates, replies, traps} = calls;
      const {kind, reply} = await step(action);
      graphAssert.ok(calls.updates === updates + 1 && !calls.pending,
        'each graph action must perform one generated update');
      graphAssert.ok(['commit', 'refusal', 'trap', 'busy'].includes(kind), 'unknown graph outcome');
      graphAssert.equal(kind === 'trap' ? calls.traps - traps : calls.replies - replies, 1,
        'graph step requires a decoded reply or an explicit canister trap');
      steps.push({action, kind, reply: coordinates(reply, true), after: await read()});
    }
    report.graph = {initial, steps};
  };
}

export function graphCalls(pic, canisterId, report) {
  const calls = {queries: 0, updates: 0, replies: 0, traps: 0, pending: 0};
  const callAs = async (actor, image, name, ...args) => {
    const method = image.wire[name];
    graphAssert.ok(method?.encodeRequest, `generated client does not export method ${name}`);
    const request = {canisterId, sender: actor, method: method.methodName, arg: method.encodeRequest(args)};
    const update = method.mode === 'update';
    calls.pending++;
    if (update) calls.updates++;
    try {
      let bytes;
      try {
        bytes = await (update ? pic.updateCall(request) : pic.queryCall(request));
      } catch (error) {
        // Match only the final transport fields in the pinned PocketIC
        // client. A rejection message can itself contain an error code.
        if (update && error instanceof Error && error.message.startsWith('Canister call failed: ')
            && /\. Error code: Canister(?:CalledTrap|Trapped)\. Certified: (?:true|false)$/.test(error.message)) {
          calls.traps++;
        }
        throw error;
      }
      const value = method.decodeResponse(bytes);
      if (update) calls.replies++;
      else calls.queries++;
      return value;
    } finally {
      calls.pending--;
    }
  };
  return {callAs, observeGraph: graphObserver(calls, report), finishGraph() {
    if (report.graph) {
      graphAssert.ok(!calls.pending && calls.updates === report.graph.steps.length,
        'unexpected calls outside the graph');
    }
  }};
}
