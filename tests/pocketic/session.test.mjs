import test from 'node:test';
import assert from 'node:assert/strict';
import {mkdtemp, writeFile, chmod, rm, mkdir, readdir} from 'node:fs/promises';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {PocketIc} from '@dfinity/pic';
import {createSession} from './session.mjs';

test('consumer sessions return fractional replica milliseconds', async t => {
  const previous = process.env.RRT_PIC_SERVER_URL;
  process.env.RRT_PIC_SERVER_URL = 'http://127.0.0.1:1';
  t.after(() => {
    if (previous === undefined) delete process.env.RRT_PIC_SERVER_URL;
    else process.env.RRT_PIC_SERVER_URL = previous;
  });
  const replicaMillis = 1_795_867_200_000.0012;
  t.mock.method(PocketIc, 'create', async () => ({
    client: {serverClient: {request() {}}, instancePath: '/instances/0'},
    getTime: async () => replicaMillis,
    tearDown: async () => {},
  }));
  const session = await createSession({binary: 'unused-on-remote-server'});
  t.after(() => session.shutdown());
  assert.equal(await session.pic.getTime(), replicaMillis);
});

test('a qualified server uses its loader without ambient development libraries', async () => {
  const directory = await mkdtemp(join(tmpdir(), 'pocketic-loader-'));
  const binary = join(directory, 'server');
  const previous = process.env.LD_LIBRARY_PATH;
  const serverSettings = Object.fromEntries(
    ['RRT_PIC_SERVER_URL', 'RRT_PIC_STATE_DIR', 'POCKET_IC_LIBRARY_PATH'].map(name => [name, process.env[name]]));
  try {
    await writeFile(binary, `#!${process.execPath}\nconsole.error('loader-path=' + process.env.LD_LIBRARY_PATH); process.exit(1);\n`);
    await chmod(binary, 0o700);
    process.env.LD_LIBRARY_PATH = '/unqualified/development/libraries';
    for (const name of Object.keys(serverSettings)) delete process.env[name];
    await assert.rejects(createSession({binary, stateDirectory: directory}), /loader-path=undefined/);
    process.env.POCKET_IC_LIBRARY_PATH = '/explicit/local/libraries';
    await assert.rejects(createSession({binary, stateDirectory: directory}), /loader-path=\/explicit\/local\/libraries/);
    await assert.rejects(createSession({binary, stateDirectory: directory, libraryPath: null}), /loader-path=undefined/);
    assert.equal(process.env.LD_LIBRARY_PATH, '/unqualified/development/libraries');
  } finally {
    if (previous === undefined) delete process.env.LD_LIBRARY_PATH;
    else process.env.LD_LIBRARY_PATH = previous;
    for (const [name, value] of Object.entries(serverSettings)) {
      if (value === undefined) delete process.env[name];
      else process.env[name] = value;
    }
    await rm(directory, {recursive: true, force: true});
  }
});

test('owned instance creation exposes its cause and bounded server stderr', async t => {
  const directory = await mkdtemp(join(tmpdir(), 'pocketic-instance-'));
  const binary = join(directory, 'server');
  const stateRoot = join(directory, 'state');
  const results = join(directory, 'results');
  const previous = Object.fromEntries(['RRT_PIC_SERVER_URL', 'RRT_PIC_STATE_DIR']
    .map(name => [name, process.env[name]]));
  t.after(async () => {
    for (const [name, value] of Object.entries(previous)) {
      if (value === undefined) delete process.env[name];
      else process.env[name] = value;
    }
    await rm(directory, {recursive: true, force: true});
  });
  await mkdir(results);
  await writeFile(join(results, 'keep.json'), '{}');
  await writeFile(binary, `#!${process.execPath}
    const {writeFileSync} = require('node:fs');
    const port = process.argv[process.argv.indexOf('--port-file') + 1];
    process.stderr.write('discarded prefix ' + 'x'.repeat(70_000) + '\\nsocket bind failed\\n', () => {
      writeFileSync(port, '12345');
    });
    setInterval(() => {}, 1000);
  `, {mode: 0o700});
  delete process.env.RRT_PIC_SERVER_URL;
  process.env.RRT_PIC_STATE_DIR = stateRoot;
  const cause = new Error('request timed out');
  const create = t.mock.method(PocketIc, 'create', async () => {throw cause});
  await assert.rejects(createSession({binary, stateDirectory: results, processingTimeoutMs: 3000}), error => {
    assert.equal(error.cause, cause);
    assert.ok(error.message.includes(`PocketIC instance creation failed (state directory: ${stateRoot}/pic-`));
    assert.ok(error.message.includes('request timed out'));
    assert.ok(error.message.endsWith('socket bind failed'));
    assert.ok(!error.message.includes('discarded prefix'));
    return true;
  });
  assert.equal(create.mock.callCount(), 1);
  assert.equal(create.mock.calls[0].arguments[1].processingTimeoutMs, 3000);
  assert.deepEqual(await readdir(stateRoot), []);
  assert.deepEqual(await readdir(results), ['keep.json']);
});
