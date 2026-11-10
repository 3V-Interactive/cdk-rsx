import {isAbsolute} from 'node:path';
import {pathToFileURL} from 'node:url';

const selected = process.env.CDK_RSX_WIRE_RUNTIME;
if (selected && !isAbsolute(selected)) throw new Error('CDK_RSX_WIRE_RUNTIME must be an absolute module path.');
const runtimeUrl = selected ? pathToFileURL(selected) : new URL('./.generated/wire-runtime.mjs', import.meta.url);
export const runtimeSourceUrls = Object.freeze([runtimeUrl.href, new URL('./wire-codec.mjs', runtimeUrl).href]);
let runtime;
try {
  runtime = await import(runtimeUrl);
} catch (error) {
  if (error.code === 'ERR_MODULE_NOT_FOUND') {
    throw new Error(`Generated IC Wire host runtime is missing at ${runtimeUrl}. Run the host suite through tools/test.py or prepare tests/pocketic/.generated with the SDK helper.`, {cause: error});
  }
  throw error;
}

if (typeof runtime.createMethodCodec !== 'function' || typeof runtime.createPayloadCodec !== 'function') {
  throw new Error('Generated IC Wire host runtime does not export the SDK method and payload codecs.');
}

export const createMethodCodec = runtime.createMethodCodec;
export const createPayloadCodec = runtime.createPayloadCodec;
