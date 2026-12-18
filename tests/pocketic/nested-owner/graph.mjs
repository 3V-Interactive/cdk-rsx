// Use the same coordinates as Nested.tla and nested.rs. State comes only
// from the public selectors and the original records returned over Wire.
import assert from 'node:assert/strict';

export async function seed({baseline, call, observeGraph, canisterId}) {
  const {request} = baseline.descriptor.methods.find(method => method.name === 'publish');
  const codec = baseline.createPayloadCodec({
    schema: request, bytes: 1024, nodes: 4096, depth: 8,
  }, baseline.descriptor.types);
  const keys = [null, 'A', 'B'];
  const roadKey = name => {
    const index = keys.indexOf(name);
    assert.ok(index > 0);
    return index;
  };
  const entry = ([id, road, zone]) => [Number(id), roadKey(road), Number(zone)];
  await observeGraph({
    actions: [
      [0, 0, 1], [1, 2, 2], [1, 1, 3], [2, 2, 1], [2, 1, 3],
      [3, 1, 2], [0, 0, 0], [3, 2, 2],
    ],
    async project() {
      const {last, count, compact, index} = await call(baseline, 'snapshot');
      const {ok: page} = await call(baseline, 'get_blocks', 0n, 8);
      assert.equal(page.log_length, BigInt(page.blocks.length));
      const actions = page.blocks.flatMap(({id, block}, i) => {
        assert.equal(id, BigInt(i));
        assert.deepEqual(block.header.context.source, canisterId.toUint8Array());
        assert.equal(block.disclosure.tag, 'Original');
        const [{number, road, zone, reason}] = codec.decode(block.disclosure.value.payload);
        assert.equal(reason, 'Work');
        return entry([number, road, zone]);
      });
      return [Number(last), Number(count), Number(compact), ...index.rows.flatMap(entry),
        -2, ...index.roads.flatMap(([road, id]) => [roadKey(road), Number(id)]),
        -2, ...index.zones.flatMap(([zone, id]) => [Number(zone), Number(id)]),
        -2, ...actions];
    },
    async step([id, k, z]) {
      if (id === 0) {
        await call(baseline, 'set_compact', Boolean(z));
        return {kind: 'commit', reply: [-1]};
      }
      const result = await call(baseline, 'publish', {
        number: BigInt(id), road: keys[k], zone: BigInt(z), reason: 'Work',
      });
      if ('ok' in result) return {kind: 'commit', reply: [Number(result.ok)]};
      assert.equal(result.err.tag, 'App');
      const code = {NumberAlreadyUsed: 1, UnknownZone: 2, RoadInUse: 3}[result.err.value.tag];
      return {kind: 'refusal', reply: [code]};
    },
  });
}
