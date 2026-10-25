import {readFile, mkdir, writeFile} from 'node:fs/promises';
import {spawnSync} from 'node:child_process';
import {fileURLToPath} from 'node:url';
import {generateProjects} from '../../../../generator/inspection.mjs';

process.chdir(fileURLToPath(new URL('../../../../', import.meta.url)));
const projects = JSON.parse(await readFile('generator/projects.json'));
await generateProjects(projects.filter(p => p.document.startsWith('examples/reactor/fourcans/')));
function run(cmd, args) {
  const result = spawnSync(cmd, args, {encoding: 'utf8'});
  if (result.status !== 0) throw new Error(result.stderr || result.stdout);
  return result.stdout.trim();
}
const moc = './helpers/moc.sh';
await mkdir('checks/build', {recursive: true});
run(moc, [...run('mops', ['sources']).split(/\s+/), '--enhanced-orthogonal-persistence', '--idl', '--stable-types',
  '-o', 'checks/build/reactor_cell.wasm', 'examples/reactor/fourcans/main.mo']);
await writeFile('checks/build/reactor_cell.idl.mjs', run('didc', ['bind', 'checks/build/reactor_cell.did', '--target', 'js']) + '\n');
console.log('Built four-canister Reactor workload (seven compiled graphs per canister).');
