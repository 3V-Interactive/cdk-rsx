import test from 'node:test';
import assert from 'node:assert/strict';
import {mkdtemp, writeFile, chmod, rm} from 'node:fs/promises';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {createSession} from './session.mjs';

test('a qualified server uses its loader without ambient development libraries', async () => {
  const directory = await mkdtemp(join(tmpdir(), 'pocketic-loader-'));
  const binary = join(directory, 'server');
  const previous = process.env.LD_LIBRARY_PATH;
  const serverSettings = Object.fromEntries(['RRT_PIC_SERVER_URL', 'RRT_PIC_STATE_DIR'].map(name => [name, process.env[name]]));
  try {
    await writeFile(binary, `#!${process.execPath}\nconsole.error('loader-path=' + process.env.LD_LIBRARY_PATH); process.exit(1);\n`);
    await chmod(binary, 0o700);
    process.env.LD_LIBRARY_PATH = '/unqualified/development/libraries';
    for (const name of Object.keys(serverSettings)) delete process.env[name];
    await assert.rejects(createSession({binary, stateDirectory: directory}), /loader-path=undefined/);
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
