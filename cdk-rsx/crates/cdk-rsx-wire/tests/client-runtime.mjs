// Root supplies the exact compiled SDK adapter; this test never builds assets.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {test} from 'node:test';
import {pathToFileURL} from 'node:url';
import {resolve} from 'node:path';

assert.ok(process.env.CDK_RSX_WIRE_RUNTIME, 'Set CDK_RSX_WIRE_RUNTIME to the generated wire-runtime.mjs');
const {createMethodCodec, createPayloadCodec, WireError} = await import(pathToFileURL(resolve(process.env.CDK_RSX_WIRE_RUNTIME)).href);
const limits = {bytes:4096,nodes:4096,depth:32};
const tuple = items => ({k:'extension-tuple',items,extensions:[]});
const codec = (schema, types = {}, checks = {}, policy = limits) => {
  const wire = createPayloadCodec({schema:tuple([schema]),...policy},types,checks);
  return {encode: value => wire.encode([value]), decode: bytes => wire.decode(bytes)[0]};
};
const rejected = (action, code) => assert.throws(action,error => error instanceof WireError && (!code || error.code === code));

test('SDK domain scalar byte goldens and canonical constraints', () => {
  const nat = codec({k:'nat'}), int = codec({k:'int'}), principal = codec({k:'principal'});
  for (const [value,bytes] of [[0n,[0]],[255n,[1,255]],[256n,[2,0,1]],[(1n<<128n)-1n,[16,...Array(16).fill(255)]]]) {
    assert.deepEqual([...nat.encode(value)],[...bytes,0]); assert.equal(nat.decode(Uint8Array.from([...bytes,0])),value);
  }
  assert.deepEqual([...int.encode(-256n)],[1,2,0,1,0]);
  assert.equal(int.decode(Uint8Array.from([1,2,0,1,0])),-256n);
  assert.deepEqual([...principal.encode(Uint8Array.from([1,2,3]))],[3,1,2,3,0]);
  rejected(() => nat.encode(-1n),'value');
  rejected(() => nat.decode(Uint8Array.from([1,0,0])),'malformed');
  rejected(() => int.decode(Uint8Array.from([1,0,0])),'malformed');
  rejected(() => principal.encode(new Uint8Array(30)),'value');
});

test('Serde byte arrays keep their prefix and enforce the exact length on both paths', () => {
  const field = {k:'bytes',min:2,max:2}, bytes = Uint8Array.of(1,8);
  const fixed = codec(field);
  assert.deepEqual(fixed.encode(bytes),Uint8Array.of(2,1,8,0));
  assert.deepEqual(fixed.decode(Uint8Array.of(2,1,8,0)),bytes);
  for (const length of [0,1,3]) {
    const invalid = new Uint8Array(length);
    rejected(() => fixed.encode(invalid),length > 2 ? 'limit' : 'value');
    rejected(() => fixed.decode(Uint8Array.of(length,...invalid,0)),length > 2 ? 'limit' : 'malformed');
  }
  const mixed = codec({k:'tuple',items:[{k:'nat'},field]});
  assert.deepEqual(mixed.decode(mixed.encode([3n,bytes])),[3n,bytes]);
  rejected(() => mixed.encode([3n,Uint8Array.of(8)]),'value');
  rejected(() => mixed.decode(Uint8Array.of(1,3,1,8,0)),'malformed');
  assert.deepEqual(codec({k:'bytes',max:2}).encode(Uint8Array.of(8)),Uint8Array.of(1,8,0));
  assert.deepEqual(codec({k:'bytes',min:0,max:0}).encode(new Uint8Array()),Uint8Array.of(0,0));
});

test('plain floats accept IEEE values within the original scalar budgets', () => {
  for (const [bits, infinity, subnormal] of [
    [32,[0,0,128,127],2 ** -149], [64,[0,0,0,0,0,0,240,127],Number.MIN_VALUE],
  ]) {
    const schema = {k:'float',bits,allowNonFinite:true};
    const exact = {bytes:bits / 8 + 1,nodes:2,depth:2};
    const plain = codec(schema,{},{},exact);
    const frame = Uint8Array.of(...infinity,0);
    assert.deepEqual(plain.encode(Infinity),frame);
    assert.equal(plain.decode(frame),Infinity);
    const nan = frame.slice();
    nan[0] = 1; // A non-canonical NaN payload from a Rust producer.
    assert.ok(Number.isNaN(plain.decode(nan)));
    for (const value of [0,-0,1.25,subnormal,Infinity,-Infinity,NaN]) {
      assert.equal(plain.decode(plain.encode(value)),value);
    }
    rejected(() => plain.encode('Infinity'),'value');
    if (bits === 32) rejected(() => plain.encode(0.1),'value');
    rejected(() => plain.decode(frame.subarray(0,-1)),'malformed');
    for (const key of ['bytes','nodes','depth']) {
      const short = codec(schema,{},{},{...exact,[key]:exact[key] - 1});
      rejected(() => short.encode(Infinity),'limit');
      rejected(() => short.decode(frame),'limit');
    }
    const mixed = codec({k:'tuple',items:[{k:'nat'},{k:'ref',name:'Plain'}]},{Plain:schema});
    assert.deepEqual(mixed.decode(mixed.encode([3n,-Infinity])),[3n,-Infinity]);
    const finite = codec({k:'float',bits});
    assert.equal(finite.decode(plain.encode(-0)),-0);
    for (const value of [Infinity,-Infinity,NaN]) {
      rejected(() => finite.encode(value),'value');
      rejected(() => finite.decode(plain.encode(value)),'malformed');
    }
    const packed = codec({k:'packed',word:'finite-f' + bits});
    const ArrayType = bits === 32 ? Float32Array : Float64Array;
    rejected(() => packed.encode(ArrayType.of(Infinity)),'value');
    rejected(() => packed.decode(Uint8Array.of(infinity.length,...infinity,0)),'malformed');
  }
});

test('non-finite float support requires unbounded plain float metadata', () => {
  const plain = {k:'float',bits:32,allowNonFinite:true};
  for (const schema of [{...plain,bits:16},{...plain,min:0},{...plain,max:1},
    {...plain,allowNonFinite:1},{...plain,k:'i'},
    Object.assign(Object.create({allowNonFinite:true}),{k:'float',bits:32})]) {
    rejected(() => codec(schema),'value');
  }
  const bounded = codec({k:'float',bits:32,min:0,max:1});
  rejected(() => bounded.encode(2),'value');
  rejected(() => bounded.decode(codec(plain).encode(NaN)),'malformed');
  const prototype = {};
  const finite = codec(Object.assign(Object.create(prototype),{k:'float',bits:32}));
  prototype.allowNonFinite = true;
  rejected(() => finite.encode(NaN),'value');
  rejected(() => finite.decode(codec(plain).encode(Infinity)),'malformed');
});

test('method and constructor payloads have sparse roots', () => {
  const request = tuple([{k:'principal'},{k:'nat'}]);
  const method = createMethodCodec({request,response:tuple([{k:'int'}]),requestBytes:128,responseBytes:128,
    requestNodes:64,responseNodes:64,requestDepth:16,responseDepth:16});
  const value = [Uint8Array.from([1,2]),256n];
  assert.deepEqual([...method.encodeRequest(value)],[2,1,2,2,0,1,0]);
  assert.deepEqual(method.decodeRequest(method.encodeRequest(value)),value);
  assert.deepEqual([...method.encodeResponse(-1n)],[1,1,1,0]);
  assert.equal(method.decodeResponse(method.encodeResponse(-1n)),-1n);
  const init = codec({k:'unit'},{},{},{bytes:1,nodes:8,depth:4});
  assert.deepEqual(init.encode(null),Uint8Array.of(0)); assert.equal(init.decode(Uint8Array.of(0)),null);
  const zeroBudget = {schema:tuple([]),...limits,bytes:0};
  rejected(() => createPayloadCodec(zeroBudget),'value');
  assert.equal(Object.isFrozen(zeroBudget),false);
  rejected(() => createPayloadCodec({schema:{k:'unit'},...limits}),'value');
  rejected(() => createPayloadCodec({request,response:{k:'unit'},requestBytes:128}),'value');
});

test('standalone codecs honor fixed newtype layouts with and without SDK domains', () => {
  let reads = 0;
  for (const [item, value, bytes] of [[{k:'u',bits:8},7,[7,0]],[{k:'nat'},7n,[1,7,0]]]) {
    const schema = {k:'newtype',item:tuple([item])};
    const payload = createPayloadCodec({schema,...limits});
    assert.deepEqual([...payload.encode([value])],bytes);
    assert.deepEqual(payload.decode(Uint8Array.from(bytes)),[value]);
    rejected(() => createPayloadCodec({schema:{...schema,fixed:true},...limits}),'value');
    const inherited = Object.assign(Object.create({get fixed(){reads++;return true;}}),schema);
    rejected(() => createPayloadCodec({schema:inherited,...limits}),'value');
  }
  assert.equal(reads,0);
});

test('evolving methods preserve domain values across sparse records', () => {
  const record = extensions => ({k:'extension-record',fields:[{name:'amount',value:{k:'nat'}}],extensions});
  const evolve = extensions => createMethodCodec({
    request:tuple([{k:'principal'},record(extensions)]), response:tuple([{k:'int'}]),
    requestBytes:128,responseBytes:128,requestNodes:64,responseNodes:64,requestDepth:16,responseDepth:16});
  const first = evolve([]), second = evolve([{id:9,name:'delta',value:{k:'int'},required:false}]);
  const owner = Uint8Array.of(3);
  const firstBytes = first.encodeRequest([owner,{amount:7n}]);
  assert.deepEqual([...firstBytes],[1,3,1,7,0,0]);
  assert.equal(second.decodeRequest(firstBytes)[1].delta,null);
  const secondBytes = second.encodeRequest([owner,{amount:7n,delta:{some:-2n}}]);
  assert.deepEqual([...secondBytes],[1,3,1,7,5,9,3,1,1,2,0]);
  assert.equal(first.decodeRequest(secondBytes)[1].amount,7n);
  assert.equal(second.decodeRequest(secondBytes)[1].delta.some,-2n);
  assert.deepEqual([...second.encodeResponse(-2n)],[1,1,2,0]);
  assert.equal(first.decodeResponse(second.encodeResponse(-2n)),-2n);
});

test('recursive aliases project only domain branches and preserve owned bytes', () => {
  const types = {Tree:{k:'record',fields:[{name:'n',value:{k:'nat'}},{name:'body',value:{k:'bytes'}},
    {name:'children',value:{k:'list',item:{k:'ref',name:'Tree'}}}]}};
  const tree = codec({k:'ref',name:'Tree'},types);
  const value = {n:256n,body:Uint8Array.from([9,8]),children:[{n:1n,body:new Uint8Array(),children:[]}]};
  const bytes = tree.encode(value), decoded = tree.decode(bytes);
  assert.equal(decoded.n,256n); assert.equal(decoded.children[0].n,1n);
  assert.deepEqual(decoded.body,value.body); bytes.fill(0); assert.deepEqual(decoded.body,Uint8Array.from([9,8]));
  assert.deepEqual(value.body,Uint8Array.from([9,8]));
  rejected(() => tree.encode({...value,extra:1}),'value');
  const cycle = {n:0n,body:new Uint8Array(),children:[]}; cycle.children.push(cycle);
  rejected(() => tree.encode(cycle),'limit');
});

test('validators observe semantic values once, including aliases and containers', () => {
  const calls = [];
  const types = {Amount:{k:'nat',check:'amount'},Alias:{k:'ref',name:'Amount',check:'alias'}};
  const schema = {k:'record',check:'record',fields:[{name:'n',value:{k:'ref',name:'Alias'}},
    {name:'b',value:{k:'bool',check:'boolean'}}]};
  const checks = {amount:n=>{assert.equal(typeof n,'bigint');calls.push('amount');},
    alias:n=>{assert.equal(typeof n,'bigint');calls.push('alias');},
    record:n=>{assert.equal(typeof n.n,'bigint');calls.push('record');},
    boolean:b=>{assert.equal(typeof b,'boolean');calls.push('boolean');}};
  const checked = codec(schema,types,checks);
  const bytes = checked.encode({n:7n,b:true}); assert.equal(calls.length,4);
  calls.length = 0; assert.equal(checked.decode(bytes).n,7n); assert.equal(calls.length,4);
  rejected(() => codec({k:'nat',check:'missing'}).encode(1n),'value');
  const positive = codec({k:'nat',check:'positive'},{},{positive:n=>{if(n===0n) throw new WireError('value');}});
  rejected(() => positive.decode(Uint8Array.from([0,0])),'value');
});

test('ordinary schemas bypass projection under immutable codec metadata', () => {
  let reads = 0, checks = 0;
  const ordinary = codec({k:'record',fields:[{name:'n',value:{k:'u',bits:64,check:'n'}}]},
    {Unused:{k:'nat'}},{n:()=>checks++});
  assert.deepEqual([...ordinary.encode({get n(){reads++;return 7n;}})],[7,0]);
  assert.equal(reads,1); assert.equal(checks,1);
  const types = {Value:{k:'u',bits:64}}, reference = codec({k:'ref',name:'Value'},types);
  assert.equal(reference.decode(Uint8Array.from([7,0])),7n);
  assert.throws(() => {types.Value = {k:'bool'};},TypeError);
  const replacement = codec({k:'ref',name:'Value'},{Value:{k:'bool'}});
  assert.equal(replacement.decode(Uint8Array.from([1,0])),true);
});

test('codec construction freezes reachable metadata without freezing payloads', () => {
  const domain = {k:'nat'}, field = {name:'amount',value:domain}, fields = [field];
  const schema = {k:'record',fields}, unused = {k:'bool'}, types = {Unused:unused};
  const metadata = {schema:tuple([schema]),...limits}, instance = createPayloadCodec(metadata,types);
  for (const value of [metadata,types,schema,fields,field,domain]) assert.ok(Object.isFrozen(value));
  assert.equal(Object.isFrozen(unused),false);
  assert.throws(() => {domain.k = 'bool';},TypeError);
  assert.throws(() => {field.name = 'other';},TypeError);
  assert.throws(() => fields.push(field),TypeError);
  assert.throws(() => {metadata.bytes = 1;},TypeError);
  const value = {amount:1n}; instance.encode([value]); value.amount = 2n;
  assert.deepEqual([...instance.encode([value])],[1,2,0]);
  const method = {request:tuple([]),response:tuple([{k:'nat'}]),requestBytes:8,responseBytes:8,
    requestNodes:16,responseNodes:16,requestDepth:8,responseDepth:8};
  createMethodCodec(method); assert.ok(Object.isFrozen(method));
});

test('accessor or inherited metadata cannot change a frozen contract', () => {
  let calls = 0;
  const types = Object.defineProperty({},'Alias',{enumerable:true,get(){calls++;return {k:'nat'};}});
  rejected(() => codec({k:'ref',name:'Alias'},types),'value');
  rejected(() => createPayloadCodec({schema:{k:'nat'},nodes:16,depth:8,get bytes(){calls++;return 8;}}),'value');
  rejected(() => codec({get k(){calls++;return 'nat';}}),'value');
  rejected(() => codec(Object.create({k:'nat'})),'value');
  assert.equal(calls,0);
});

test('consumed scalar and bound fields require own data properties', () => {
  for (const [base,fields] of [[{bits:64},{k:'u'}],[{bits:32},{k:'float'}],
    [{max:2},{k:'array',item:{k:'nat'}}],[{word:'u64'},{k:'packed'}],
    [{max:2},{k:'bytes'}],[{min:0},{k:'u',bits:64}],[{check:'positive'},{k:'nat'}]]) {
    rejected(() => codec(Object.assign(Object.create(base),fields)),'value');
  }
});

test('bounded projection rejects hostile recursion, aliases and magnitude work', () => {
  rejected(() => codec({k:'ref',name:'Loop'},{Loop:{k:'ref',name:'Loop'}}),'value');
  rejected(() => codec({k:'ref',name:'Missing'}),'value');
  const small = codec({k:'nat'},{},{},{bytes:8,nodes:16,depth:8});
  rejected(() => small.encode(1n<<512n),'limit');
  const list = codec({k:'list',item:{k:'nat'}},{},{},{bytes:64,nodes:4,depth:8});
  rejected(() => list.encode([0n,0n,0n,0n]),'limit');
  rejected(() => codec({k:'list',item:{k:'nat'}}).encode(new Array(2)),'value');
});

test('generated method codecs match Rust evolving requests and replies at byte boundaries', () => {
  const {schema,frames} = JSON.parse(readFileSync(new URL('./evolving_frames.json',import.meta.url),'utf8'));
  const method = (record, bytes) => createMethodCodec({
    request:tuple([record]), response:tuple([record]), requestBytes:bytes, responseBytes:bytes,
    requestNodes:64, responseNodes:64, requestDepth:16, responseDepth:16,
  });
  const oldCap = 400 * 1024, cap = 2 * 1024 * 1024;
  const old = method({...schema,extensions:[]}, oldCap), current = method(schema, cap);
  const first = {__proto__:null,id:42}, absent = {__proto__:null,id:42,body:null};
  assert.deepEqual(old.encodeRequest([first]),Uint8Array.of(42,0,0));
  assert.deepEqual(current.decodeRequest(old.encodeRequest([first])),[absent]);
  assert.deepEqual(current.decodeResponse(old.encodeResponse(first)),absent);
  for (const {size,count,prefix} of frames) {
    const body = new Uint8Array(count).fill(0xa5), value = {__proto__:null,id:42,body:{some:body}};
    const frame = new Uint8Array(size);
    assert.equal(prefix.length + count + 1,size);
    frame.set(prefix);
    frame.set(body,prefix.length);
    if (size <= oldCap) {
      assert.deepEqual(old.decodeRequest(frame),[first]);
      assert.deepEqual(old.decodeResponse(frame),first);
    } else {
      rejected(() => old.decodeRequest(frame),'limit');
      rejected(() => old.decodeResponse(frame),'limit');
    }
    if (size > cap) {
      rejected(() => current.decodeRequest(frame),'limit');
      rejected(() => current.decodeResponse(frame),'limit');
      rejected(() => current.encodeRequest([value]),'limit');
      rejected(() => current.encodeResponse(value),'limit');
    }
    const admitted = size > cap ? method(schema,size) : current;
    assert.deepEqual(admitted.encodeRequest([value]),frame);
    assert.deepEqual(admitted.encodeResponse(value),frame);
    assert.deepEqual(admitted.decodeRequest(frame),[value]);
    assert.deepEqual(admitted.decodeResponse(frame),value);
  }
});

test('dense u32 methods keep compact frames and honor each client’s published cap', () => {
  const shape = tuple([{k:'list',item:{k:'u',bits:32}}]);
  const method = (bytes, nodes) => createMethodCodec({
    request:shape, response:shape, requestBytes:bytes, responseBytes:bytes,
    requestNodes:nodes, responseNodes:nodes, requestDepth:64, responseDepth:64,
  });
  const old = method(400 * 1024, 9 * 1024 * 1024);
  const bytes = 2 * 1024 * 1024;
  const current = method(bytes, 17 * 1024 * 1024);
  const page = Array(200_000).fill(1000);
  const reply = old.encodeResponse(page);
  assert.equal(reply.length, 400_004);
  assert.deepEqual(current.encodeRequest([page]), reply);
  assert.deepEqual(current.decodeResponse(reply), page);
  const full = Array(bytes - 4).fill(1);
  const frame = current.encodeResponse(full);
  assert.equal(frame.length, bytes);
  assert.deepEqual(frame.subarray(0, 3), Uint8Array.of(0xfc, 0xff, 0x7f));
  assert.equal(frame.at(-1), 0);
  assert.deepEqual(current.decodeRequest(frame), [full]);
  rejected(() => old.decodeResponse(frame), 'limit');
  full.push(1);
  rejected(() => current.encodeRequest([full]), 'limit');
  const extra = new Uint8Array(reply.length + 1);
  extra.set(reply);
  assert.throws(() => current.decodeResponse(extra), error =>
    error instanceof WireError && error.code === 'malformed' && error.reason === 'trailing_bytes');
  assert.deepEqual(current.decodeResponse(reply), page);
});
