// SDK domain values over IC Wire. This module never parses wire bytes.
import {createPayloadCodec as upstreamPayloadCodec, WireError} from './wire-codec.mjs';
export {WireError};

type Schema = Record<string, any>;
type Types = Readonly<Record<string, Schema>>;
type Checks = Readonly<Record<string, (value: unknown) => void>>;
type Node = {schema: Schema; children: Node[]; parents: Set<Node>; domain: boolean};
const fail = (code: 'value' | 'limit' | 'malformed'): never => {throw new WireError(code);};
const own = (value: object, name: PropertyKey) => Object.hasOwn(value, name);
const kinds = new Set(['unit','bool','bytes','text','u','i','float','packed','packed-i16',
  'principal','nat','int','ref','newtype','list','array','option','recover','result','tuple',
  'record','enum','extension-tuple','extension-record','open-variant']);

function dataObject(value: object, required: string[] = []) {
  if (!value || typeof value !== 'object') return fail('value');
  const descriptors = Object.getOwnPropertyDescriptors(value);
  if (required.some(key => !own(descriptors,key)) || Object.values(descriptors).some(d => !own(d,'value'))) return fail('value');
}

function graph(schema: Schema, types: Types) {
  let remaining = 65536;
  const nodes: Node[] = [], found = new WeakMap<object, Node>(), references = new Set<string>();
  const structures: object[] = [];
  function collect(value: Schema, depth: number): Node {
    if (--remaining < 0 || depth > 64) return fail('value');
    dataObject(value,['k']);
    if (!value || typeof value !== 'object' || Array.isArray(value) || !kinds.has(value.k)) return fail('value');
    for (const key of ['min','max','check','required','nonzero','fixed','allowNonFinite']) if (key in value && !own(value,key)) return fail('value');
    if (own(value,'allowNonFinite') && (value.k !== 'float' || value.allowNonFinite !== true ||
        own(value,'min') || own(value,'max'))) return fail('value');
    const known = found.get(value);
    if (known) return known;
    const node: Node = {schema: value, children: [], parents: new Set(), domain: ['principal','nat','int','packed-i16'].includes(value.k)};
    found.set(value, node); nodes.push(node);
    const child = (item: Schema) => {const next = collect(item, depth + 1); node.children.push(next); next.parents.add(node);};
    const members = (key: string, memberKeys: string[]) => {
      dataObject(value,[key]);
      const fields = value[key];
      if (!Array.isArray(fields) || fields.length > remaining) return fail('value');
      dataObject(fields); structures.push(fields);
      for (const field of fields) {
        dataObject(field,memberKeys); structures.push(field);
        if (typeof field.name !== 'string') return fail('value');
        child(field.value);
      }
    };
    switch (value.k) {
      case 'u': case 'i': dataObject(value,['bits']); break;
      case 'float':
        dataObject(value,['bits']);
        if (value.bits !== 32 && value.bits !== 64) return fail('value');
        break;
      case 'packed': dataObject(value,['word']); break;
      case 'packed-i16': dataObject(value,['max']); break;
      case 'ref':
        dataObject(value,['name']);
        if (typeof value.name !== 'string' || !own(types, value.name)) return fail('value');
        if (!own(Object.getOwnPropertyDescriptor(types,value.name)!,'value')) return fail('value');
        references.add(value.name); child(types[value.name]!); break;
      case 'newtype': case 'list': case 'array': case 'option': case 'recover':
        dataObject(value,value.k === 'array' ? ['item','max'] : ['item']); child(value.item); break;
      case 'result': dataObject(value,['ok','err']); child(value.ok); child(value.err); break;
      case 'tuple': case 'extension-tuple':
        dataObject(value,['items']);
        if (!Array.isArray(value.items) || value.items.length > remaining) return fail('value');
        dataObject(value.items); structures.push(value.items);
        for (const item of value.items) child(item);
        break;
      case 'record': case 'extension-record': members('fields',['name','value']); break;
      case 'enum': case 'open-variant': members('variants',['name','value','id']); break;
    }
    if (value.k === 'extension-record' || value.k === 'extension-tuple')
      members('extensions',['name','value','id','required']);
    return node;
  }
  const root = collect(schema, 0);
  const aliases = new Map<Node, number>();
  function checkAlias(node: Node): void {
    if (node.schema.k !== 'ref' || aliases.get(node) === 2) return;
    if (aliases.get(node) === 1) return fail('value');
    aliases.set(node, 1); checkAlias(node.children[0]!); aliases.set(node, 2);
  }
  for (const node of nodes) checkAlias(node);
  const queue = nodes.filter(node => node.domain);
  for (let index = 0; index < queue.length; index++) {
    for (const parent of queue[index]!.parents) if (!parent.domain) {parent.domain = true; queue.push(parent);}
  }
  return {root, found, references, freeze() {
    for (const node of nodes) Object.freeze(node.schema);
    for (const value of structures) Object.freeze(value);
  }};
}

function lowered(root: Node, found: WeakMap<object, Node>, references: Set<string>, types: Types) {
  const copies = new Map<Node, Schema>();
  function lower(node: Node): Schema {
    if (!node.domain) return node.schema;
    const prior = copies.get(node);
    if (prior) return prior;
    const s = node.schema;
    if (s.k === 'principal') return {k:'bytes',max:29};
    if (s.k === 'nat') return {k:'bytes'};
    if (s.k === 'int') return {k:'tuple',items:[{k:'bool'},{k:'bytes'}]};
    if (s.k === 'packed-i16') return {k:'packed',word:'i16',max:s.max};
    // Checks on projected containers belong to semantic values, not their
    // structural byte representation. The projection invokes them exactly once.
    const value: Schema = {k:s.k}; copies.set(node, value);
    for (const key of ['bits','min','max','word','name','required','nonzero','fixed']) if (own(s,key)) value[key] = s[key];
    const child = (index: number) => lower(node.children[index]!);
    const members = (key: string, start: number) => s[key].map((field: Schema, index: number) =>
      ({...field,value:child(start + index)}));
    switch (s.k) {
      case 'newtype': case 'list': case 'array': case 'option': case 'recover': value.item = child(0); break;
      case 'result': value.ok = child(0); value.err = child(1); break;
      case 'tuple': case 'extension-tuple':
        value.items = s.items.map((_: Schema, index: number) => child(index)); break;
      case 'record': case 'extension-record': value.fields = members('fields',0); break;
      case 'enum': case 'open-variant': value.variants = members('variants',0); break;
    }
    if (s.k === 'extension-record') value.extensions = members('extensions',s.fields.length);
    if (s.k === 'extension-tuple') value.extensions = members('extensions',s.items.length);
    return value;
  }
  const registry: Record<string, Schema> = Object.create(null);
  for (const name of references) registry[name] = lower(found.get(types[name]!)!);
  return {schema:lower(root), types:registry};
}

class ProjectionBudget {
  constructor(public nodes: number, readonly depth: number, public bytes: number) {}
  visit(depth: number) {if (--this.nodes < 0 || depth > this.depth) fail('limit');}
  charge(bytes: number) {if (bytes > this.bytes) fail('limit'); this.bytes -= bytes;}
}
function object(value: unknown, keys: string[]): Record<string, unknown> {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return fail('value');
  if (Reflect.ownKeys(value).length !== keys.length || keys.some(key => !own(value,key))) return fail('value');
  return value as Record<string, unknown>;
}
function check(schema: Schema, value: unknown, checks: Checks) {
  if (schema.check !== undefined) {
    if (typeof schema.check !== 'string' || !own(checks,schema.check)) return fail('value');
    const validate = checks[schema.check];
    if (typeof validate !== 'function') return fail('value');
    validate(value);
  }
}
function magnitude(value: bigint, budget: ProjectionBudget, prefix: number): Uint8Array {
  if (value < 0n) return fail('value');
  const available = Math.max(0,budget.bytes - prefix);
  // Refuse oversized integers before allocating a hexadecimal representation.
  if ((value >> (BigInt(available) * 8n)) !== 0n) return fail('limit');
  if (value === 0n) {budget.charge(prefix); return new Uint8Array();}
  const hex = value.toString(16), length = Math.ceil(hex.length / 2);
  budget.charge(prefix + length);
  const bytes = new Uint8Array(length);
  for (let index = 0; index < length; index++) {
    const end = hex.length - index * 2;
    bytes[index] = Number.parseInt(hex.slice(Math.max(0,end - 2),end),16);
  }
  return bytes;
}
const hexByte = Array.from({length:256},(_,byte) => byte.toString(16).padStart(2,'0'));
function integer(value: unknown, budget: ProjectionBudget, prefix: number): bigint {
  if (!(value instanceof Uint8Array)) return fail('malformed');
  if (value.length && value[value.length - 1] === 0) return fail('malformed');
  budget.charge(prefix + value.length);
  if (!value.length) return 0n;
  // Bounded chunks avoid a separate string object for every magnitude byte.
  const chunks: string[] = [];
  for (let end = value.length; end > 0;) {
    const start = Math.max(0,end - 512); let chunk = '';
    while (end > start) chunk += hexByte[value[--end]!]!;
    chunks.push(chunk);
  }
  return BigInt('0x' + chunks.join(''));
}
function project(node: Node, value: unknown, encode: boolean, budget: ProjectionBudget, checks: Checks, depth = 1): unknown {
  if (!node.domain) return value;
  const s = node.schema;
  if (encode) check(s,value,checks);
  if (s.k !== 'ref') budget.visit(depth);
  const child = (index: number, item: unknown) => project(node.children[index]!,item,encode,budget,checks,depth + 1);
  const extension = (index: number, field: Schema, item: unknown) => {
    budget.visit(depth + 1);
    if (field.required) return child(index,item);
    return item === null ? null : {some:child(index,object(item,['some']).some)};
  };
  let result: unknown;
  switch (s.k) {
    case 'ref': result = project(node.children[0]!,value,encode,budget,checks,depth); break;
    case 'packed-i16': result = value; break;
    case 'principal':
      if (!(value instanceof Uint8Array) || value.length > 29) return fail(encode ? 'value' : 'malformed');
      budget.charge(1 + value.length); result = value; break;
    case 'nat':
      if (encode && typeof value !== 'bigint') return fail('value');
      result = encode ? magnitude(value as bigint,budget,1) : integer(value,budget,1); break;
    case 'int':
      if (encode) {
        if (typeof value !== 'bigint') return fail('value');
        result = [value < 0n,magnitude(value < 0n ? -value : value,budget,2)];
      } else {
        if (!Array.isArray(value) || value.length !== 2 || typeof value[0] !== 'boolean') return fail('malformed');
        const n = integer(value[1],budget,2);
        if (value[0] && n === 0n) return fail('malformed');
        result = value[0] ? -n : n;
      }
      break;
    case 'newtype': result = child(0,value); break;
    case 'option': case 'recover':
      result = value === null ? null : {some:child(0,object(value,['some']).some)}; break;
    case 'result': {
      const ok = !!value && typeof value === 'object' && own(value,'ok');
      const key = ok ? 'ok' : 'err'; result = {[key]:child(ok ? 0 : 1,object(value,[key])[key])}; break;
    }
    case 'list': case 'array': case 'tuple': case 'extension-tuple': {
      if (!Array.isArray(value)) return fail('value');
      if (value.length > budget.nodes) return fail('limit');
      if (s.max !== undefined && value.length > s.max) return fail('limit');
      const tuple = s.k === 'tuple' || s.k === 'extension-tuple';
      if ((s.k === 'array' && value.length !== s.max) || (tuple && value.length !== node.children.length)) return fail('value');
      const output: unknown[] = new Array(value.length);
      for (let i = 0; i < value.length; i++) {
        if (!own(value,i)) return fail('value');
        output[i] = s.k === 'extension-tuple' && i >= s.items.length
          ? extension(i,s.extensions[i - s.items.length],value[i])
          : child(tuple ? i : 0,value[i]);
      }
      result = output; break;
    }
    case 'record': case 'extension-record': {
      const fields = s.fields as Schema[], extensions = (s.k === 'extension-record' ? s.extensions : []) as Schema[];
      const input = object(value,[...fields,...extensions].map(field => field.name));
      const output: Record<string, unknown> = Object.create(null);
      fields.forEach((field,index) => {output[field.name] = child(index,input[field.name]);});
      extensions.forEach((field,index) => {output[field.name] = extension(fields.length + index,field,input[field.name]);});
      result = output; break;
    }
    case 'enum': case 'open-variant': {
      if (s.k === 'open-variant' && !s.required && value === null) {result = null; break;}
      const input = object(value,['tag','value']);
      const index = (s.variants as Schema[]).findIndex(variant => variant.name === input.tag);
      if (index < 0) return fail('value');
      result = {tag:input.tag,value:child(index,input.value)}; break;
    }
    default: return fail('value');
  }
  if (!encode) check(s,result,checks);
  return result;
}

/** Standalone unframed payload metadata: schema, bytes, nodes and depth. */
export function createPayloadCodec(metadata: unknown, registry: unknown = {}, checks: Checks = {}) {
  const meta = metadata as {schema:Schema;bytes:number;nodes:number;depth:number}, types = registry as Types;
  dataObject(meta,['schema','bytes','nodes','depth']);
  if (!types || typeof types !== 'object' || Array.isArray(types)) return fail('value');
  for (const key of ['bytes','nodes','depth'] as const) {
    if (!Number.isSafeInteger(meta[key]) || meta[key] < 1) return fail('value');
  }
  const prepared = graph(meta.schema,types);
  // Metadata is one contract for the codec's lifetime. Freeze only reachable
  // schema structure; unrelated definitions and all payload values stay owned.
  prepared.freeze(); Object.freeze(meta); Object.freeze(types);
  // Ordinary schemas receive the upstream codec directly, with no value walk,
  // metadata rewrite, output copy or duplicated primitive validation.
  if (!prepared.root.domain) return upstreamPayloadCodec(meta,types,checks);
  const wire = lowered(prepared.root,prepared.found,prepared.references,types);
  const codec = upstreamPayloadCodec({...meta,schema:wire.schema},wire.types,checks);
  const budget = () => new ProjectionBudget(meta.nodes,meta.depth,meta.bytes);
  return {
    encode(value: unknown): Uint8Array {return codec.encode(project(prepared.root,value,true,budget(),checks));},
    decode(bytes: Uint8Array): unknown {
      try {return project(prepared.root,codec.decode(bytes),false,budget(),checks);}
      catch (error) {if (error instanceof WireError) throw error; return fail('malformed');}
    }
  };
}

/** Public methods compose two payload contracts; no synthetic envelope or ID. */
export function createMethodCodec(metadata: unknown, types: unknown = {}, checks: Checks = {}) {
  const meta = metadata as Record<string, any>;
  dataObject(meta,['request','response','requestBytes','responseBytes','requestNodes','responseNodes','requestDepth','responseDepth']);
  const side = (name: string) => createPayloadCodec({schema:meta[name],bytes:meta[name+'Bytes'],
    nodes:meta[name+'Nodes'],depth:meta[name+'Depth']},types,checks);
  const request = side('request'), response = side('response');
  Object.freeze(meta);
  if ('evolution' in meta || meta.request.k !== 'extension-tuple' ||
      meta.response.k !== 'extension-tuple' || meta.response.items.length !== 1 || meta.response.extensions.length !== 0)
    return fail('value');
  return {encodeRequest:request.encode,decodeRequest:request.decode,
    encodeResponse:(value: unknown) => response.encode([value]),
    decodeResponse:(bytes: Uint8Array) => (response.decode(bytes) as [unknown])[0]};
}
