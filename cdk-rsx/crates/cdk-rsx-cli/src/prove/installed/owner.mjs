// This file is appended only to an owner driver. Keep big integers distinct
// from text (including a text field whose actual value starts with "$").
function wireValue(value, actor) {
  if (typeof value === 'string' && value.startsWith('$')) {
    if (value.startsWith('$$')) return value.slice(1);
    if (/^\$int:(0|-?[1-9][0-9]*)$/.test(value)) return BigInt(value.slice(5));
    const role = value === '$actor' ? actor : value.slice(1);
    assert(Object.hasOwn(actors, role), 'unknown Wire placeholder ' + value);
    return actors[role].toUint8Array();
  }
  if (Array.isArray(value)) return value.map(v => wireValue(v, actor));
  if (value && typeof value === 'object') {
    return Object.fromEntries(Object.entries(value).map(([k, v]) => [k, wireValue(v, actor)]));
  }
  return value;
}

function observed(value) {
  return JSON.parse(JSON.stringify(value, (_, v) => {
    if (typeof v === 'bigint') return '$int:' + v;
    if (typeof v === 'string' && v.startsWith('$')) return '$' + v;
    if (v instanceof Uint8Array) return Array.from(v);
    if (typeof v === 'number') assert(Number.isSafeInteger(v) && !Object.is(v, -0), 'expected a safe integer');
    return v;
  }));
}

function encodeArgs(wire, values) {
  const bytes = wire.encodeRequest(values);
  assert.deepEqual(observed(wire.decodeRequest(bytes)), observed(values), 'lossy request arguments');
  return bytes;
}

async function owner(ctx) {
  const {baseline, canisterId, pic} = ctx;
  const query = client(ctx, 'query');
  const read = Object.entries(spec.projection).map(([key, {method, args, actor = 'guest'}]) => {
    const values = wireValue(args, actor);
    const wire = baseline.wire[method];
    assert.equal(wire?.methodName, method);
    return {key, method, values, actor, identity: stringify([actor, method, encodeArgs(wire, values)])};
  });
  assert.equal(new Set(read.map(r => r.identity)).size, read.length, 'duplicate projection query');
  const event = spec.history && baseline.createPayloadCodec({
    schema: {k: 'extension-tuple', items: [{k: 'ref', name: spec.history.eventType}], extensions: []},
    bytes: 65536, nodes: 65536, depth: 32,
  }, baseline.descriptor.types);
  async function snapshot() {
    const rows = Object.create(null);
    for (const {key, method, values, actor} of read) {
      rows[key] = observed(await query(actor, method, ...values));
    }
    const blocks = event ? await history(query, canisterId, spec.history.method, spec.history) : [];
    return {rows, blocks};
  }

  const initial = await snapshot();
  const steps = [];
  for (const [i, step] of spec.steps.entries()) {
    const {actor, method} = step;
    const values = wireValue(step.args, actor);
    const wire = baseline.wire[method];
    assert.equal(wire?.mode, 'update');
    assert.equal(wire.methodName, method);
    if (step.reply === null) {
      // Wire uses null for both None and unit. Only the latter is success.
      const schema = baseline.descriptor.methods.find(m => m.name === method).response;
      assert.equal(schema.items[0].k, step.outcome === 'refuse' ? 'option' : 'unit');
    }
    const request = {sender: actors[actor], canisterId, method, arg: encodeArgs(wire, values)};
    const row = {action: [actor, method, i], actor: request.sender.toText(), args: observed(values)};
    if (step.advanceMs) {
      const start = await pic.getTime();
      await pic.advanceTime(step.advanceMs);
      await pic.tick();
      row.elapsedMs = Math.floor(await pic.getTime()) - Math.floor(start);
      row.afterTick = await snapshot();
    }
    if (event && step.outcome === 'commit') {
      const expected = wireValue(step.event, actor);
      const encoded = event.encode([expected]);
      assert.deepEqual(observed(event.decode(encoded)[0]), observed(expected), 'lossy event mapping');
      row.eventHex = Buffer.from(encoded).toString('hex');
    }
    // Separate explicit traps from canister rejections. Transport, codec and host failures are
    // incomplete evidence even if their text happens to match a trap marker.
    let response;
    try {
      response = await pic.updateCall(request);
    } catch (error) {
      const match = /^Canister call failed: ([\s\S]*)\. Reject code: [^.]+\. Error code: (CanisterCalledTrap|CanisterRejectedMessage)\. Certified: \w+$/.exec(error.message);
      if (!match) throw error;
      row[match[2] === 'CanisterCalledTrap' ? 'trap' : 'reject'] = match[1];
    }
    if (response !== undefined) row.reply = observed(wire.decodeResponse(response));
    steps.push({...row, ...await snapshot()});
  }
  await writeFile(process.env.CDK_RSX_OBSERVATIONS, stringify({
    wasmSha256: baseline.wasmSha256, canister: canisterId.toText(), initial, steps,
  }), {flag: 'wx'});
}
