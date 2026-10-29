let runtime;
try {
  runtime = await import('./.generated/wire-runtime.mjs');
} catch (error) {
  if (error.code === 'ERR_MODULE_NOT_FOUND') {
    throw new Error('Generated IC Wire host runtime is missing. Prepare tests/pocketic/.generated with the SDK wire-runtime helper before running host clients.', {cause: error});
  }
  throw error;
}

if (typeof runtime.createMethodCodec !== 'function' || typeof runtime.createPayloadCodec !== 'function') {
  throw new Error('Generated IC Wire host runtime does not export the SDK method and payload codecs.');
}

export const createMethodCodec = runtime.createMethodCodec;
export const createPayloadCodec = runtime.createPayloadCodec;
