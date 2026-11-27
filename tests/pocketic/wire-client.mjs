// PocketIC transport for the SDK's generated Wire interface; codec stays shared.
import {createMethodCodec} from './wire-runtime.mjs';

const interfaces = new WeakMap();

function contracts(iface) {
  let cached = interfaces.get(iface);
  if (cached) return cached;
  if (iface?.format !== 'cdk-rsx-wire-v1' || iface.encoding !== 'postcard') {
    throw new TypeError('Unsupported Wire interface');
  }
  const types = iface.types, methods = new Map();
  for (const method of iface.methods) {
    if (methods.has(method.name)) throw new TypeError(`Duplicate Wire method: ${method.name}`);
    methods.set(method.name, {method, codec: createMethodCodec(method, types)});
  }
  cached = {types, methods};
  interfaces.set(iface, cached);
  return cached;
}

function shape(schema, types) {
  let left = Object.keys(types).length + 1;
  while (schema.k === 'ref') {
    if (--left < 0 || !Object.hasOwn(types, schema.name)) throw new TypeError('Invalid Wire type reference');
    schema = types[schema.name];
  }
  return schema;
}

// These conversions only adapt JS host values: Principal inputs, byte arrays,
// and ordinary own-property records. Options/results/enums keep Wire's direct
// representation. Serialization and all wire validation stay in runtime.mjs.
function hostValue(schema, value, types, output, depth, maximum) {
  if (depth > maximum) throw new RangeError('Wire value exceeds depth limit');
  const s = shape(schema, types);
  const child = (item, v) => hostValue(item, v, types, output, depth + 1, maximum);
  const extension = (field, v) => field.required ? child(field.value, v)
    : v === null ? null : mapPayload(v, 'some', field.value, child);
  switch (s.k) {
    case 'newtype': return child(s.item, value);
    case 'principal': return !output && value?.toUint8Array ? value.toUint8Array() : value;
    case 'list':
    case 'array': {
      const byte = shape(s.item, types);
      if (byte.k === 'u' && byte.bits === 8) {
        return output ? Uint8Array.from(value) : value instanceof Uint8Array ? Array.from(value) : value;
      }
      return Array.isArray(value) ? value.map(v => child(s.item, v)) : value;
    }
    case 'tuple':
    case 'extension-tuple': return Array.isArray(value) ? value.map((v, i) => {
      if (s.items[i]) return child(s.items[i], v);
      const field = s.k === 'extension-tuple' && s.extensions[i - s.items.length];
      return field ? extension(field, v) : v;
    }) : value;
    case 'record':
    case 'extension-record': {
      if (!value || typeof value !== 'object' || Array.isArray(value)) return value;
      const fields = new Map(s.fields.map(field => [field.name, field.value]));
      const extensions = new Map((s.k === 'extension-record' ? s.extensions : []).map(field => [field.name, field]));
      return Object.fromEntries(Reflect.ownKeys(value).map(key => {
        const field = extensions.get(key);
        if (field) return [key, extension(field, value[key])];
        return [key, fields.has(key) ? child(fields.get(key), value[key]) : value[key]];
      }));
    }
    case 'option':
    case 'recover': return value === null ? null : mapPayload(value, 'some', s.item, child);
    case 'result': return value && Object.hasOwn(value, 'ok')
      ? mapPayload(value, 'ok', s.ok, child) : mapPayload(value, 'err', s.err, child);
    case 'enum':
    case 'open-variant': {
      const variant = s.variants.find(v => v.name === value?.tag);
      return variant ? mapPayload(value, 'value', variant.value, child) : value;
    }
    default: return value;
  }
}

function mapPayload(value, key, schema, child) {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return value;
  return Object.fromEntries(Reflect.ownKeys(value).map(name => [name,
    name === key ? child(schema, value[name]) : value[name]]));
}

function contract(iface, name) {
  const all = contracts(iface), selected = all.methods.get(name);
  if (!selected) throw new TypeError(`Unknown Wire method: ${name}`);
  return {...selected, types: all.types};
}

export function encodeWireArgs(iface, name, args) {
  const {method, codec, types} = contract(iface, name);
  return codec.encodeRequest(hostValue(method.request, method.evolution || args.length ? args : null,
    types, false, 1, method.requestDepth));
}

export function decodeWireResponse(iface, name, bytes) {
  const {method, codec, types} = contract(iface, name);
  const schema = method.evolution ? method.response.items[0] : method.response;
  return hostValue(schema, codec.decodeResponse(bytes), types, true, method.evolution ? 2 : 1, method.responseDepth);
}

export function encodeWireInit(iface, args) {
  const {types} = contracts(iface), init = iface.constructor;
  if (init === null) {
    if (args.length) throw new TypeError('Canister has no constructor arguments');
    return new Uint8Array();
  }
  // Constructors have no response; the shared codec's unused response contract
  // is unit. This does not add a frame or any bytes to the request.
  const codec = createMethodCodec({...init, response: {k: 'unit'},
    responseBytes: 1, responseNodes: 1, responseDepth: 1}, types);
  return codec.encodeRequest(hostValue(init.request, args.length ? args : null,
    types, false, 1, init.requestDepth));
}

export function createWireActor({pic, canisterId, interface: iface, sender}) {
  const {methods} = contracts(iface), actor = Object.create(null);
  if (methods.has('setPrincipal')) throw new TypeError('Wire method conflicts with actor sender setter');
  actor.setPrincipal = principal => {sender = principal;};
  for (const {method} of methods.values()) {
    if (!['query', 'composite_query', 'update'].includes(method.mode)) {
      throw new TypeError(`Unsupported Wire method mode: ${method.mode}`);
    }
    actor[method.name] = async (...args) => {
      const request = {canisterId, sender, method: method.name, arg: encodeWireArgs(iface, method.name, args)};
      const bytes = method.mode === 'update' ? await pic.updateCall(request) : await pic.queryCall(request);
      return decodeWireResponse(iface, method.name, bytes);
    };
  }
  return actor;
}
