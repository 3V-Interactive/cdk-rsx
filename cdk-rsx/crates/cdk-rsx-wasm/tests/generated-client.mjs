// Usage: node generated-client.mjs PATH_TO_CDK_RSX_WASM PATH_TO_TYPESCRIPT_LIB_TSC_JS
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {mkdtempSync, rmSync, writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join, resolve} from 'node:path';
import {pathToFileURL} from 'node:url';

const [tool, tsc] = process.argv.slice(2);
assert.ok(tool && tsc,
  'Usage: node generated-client.mjs PATH_TO_CDK_RSX_WASM PATH_TO_TYPESCRIPT_LIB_TSC_JS');
const compiler = resolve(tsc);
assert.equal(execFileSync(process.execPath, [compiler, '--version'], {encoding: 'utf8'}).trim(),
  'Version 5.9.3');

const directory = mkdtempSync(join(tmpdir(), 'rsx-generated-client-'));
try {
  writeFileSync(join(directory, 'package.json'), '{"type":"module"}');
  const tuple = items => ({k: 'extension-tuple', items, extensions: []});
  const descriptor = {
    format: 'cdk-rsx-wire-v1', encoding: 'postcard', constructor: null, types: {},
    methods: [{
      name: 'echo', mode: 'query',
      request: tuple([{k: 'nat'}]), response: tuple([{k: 'nat'}]),
      requestBytes: 128, responseBytes: 128,
    }],
  };
  writeFileSync(join(directory, 'interface.json'), JSON.stringify(descriptor));
  const run = (binary, args) => execFileSync(binary, args, {cwd: directory, stdio: 'inherit'});
  run(resolve(tool), ['wire-bindings', 'interface.json', 'example.wire.ts', '--javascript']);
  // NodeNext resolves the .mjs specifiers to the generated .mts sources.
  run(process.execPath, [compiler, '--noEmit', '--strict', '--module', 'nodenext',
    '--target', 'es2022', '--erasableSyntaxOnly', 'example.wire.ts']);
  const {echo} = await import(pathToFileURL(join(directory, 'example.wire.ts')));
  const bytes = Uint8Array.of(2, 0, 1, 0);
  assert.deepEqual(echo.encodeRequest([256n]), bytes);
  assert.deepEqual(echo.decodeRequest(bytes), [256n]);
  assert.deepEqual(echo.encodeResponse(256n), bytes);
  assert.equal(echo.decodeResponse(bytes), 256n);
  console.log('PASS: generated Wire client type-checks with erasableSyntaxOnly and round-trips');
} finally {
  rmSync(directory, {recursive: true, force: true});
}
