import assert from 'node:assert/strict';
import {test} from 'node:test';
import {mkdtemp, writeFile, chmod, readdir, rm} from 'node:fs/promises';
import {join} from 'node:path';
import {tmpdir} from 'node:os';
import {session} from './session.mjs';

test('RRT uses the short scratch root and removes only its owned session directory', async () => {
  const directory = await mkdtemp(join(tmpdir(), 'rrt-session-'));
  const binary = join(directory, 'server');
  const names = ['CDK_RSX_BENCH_TMPDIR', 'RRT_PIC_SERVER_URL', 'RRT_PIC_STATE_DIR', 'TMPDIR'];
  const previous = Object.fromEntries(names.map(name => [name, process.env[name]]));
  try {
    await writeFile(binary, `#!${process.execPath}\nconsole.error('state-root=' + process.env.TMPDIR); process.exit(1);\n`);
    await chmod(binary, 0o700);
    delete process.env.RRT_PIC_SERVER_URL;
    process.env.CDK_RSX_BENCH_TMPDIR = join(directory, 'short');
    process.env.TMPDIR = join(directory, 'long-worker-output'.repeat(10));
    for (const override of [false, true]) {
      if (override) process.env.RRT_PIC_STATE_DIR = join(directory, 'explicit');
      else delete process.env.RRT_PIC_STATE_DIR;
      const expected = override ? process.env.RRT_PIC_STATE_DIR : process.env.CDK_RSX_BENCH_TMPDIR;
      await assert.rejects(session({application: [{}]}, {binary}), error => {
        assert.ok(error.message.includes(`state-root=${expected}/pic-`), error.message);
        return true;
      });
      assert.deepEqual(await readdir(expected), [], 'Only this session child was removed');
    }
  } finally {
    for (const name of names) {
      if (previous[name] === undefined) delete process.env[name];
      else process.env[name] = previous[name];
    }
    await rm(directory, {recursive: true, force: true});
  }
});
