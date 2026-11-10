#!/usr/bin/env node
// Proximity populations on the existing LOS fixture and generic GC runtime.
import {resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
import {PROXIMITY_PROGRAMS,STAGES} from '../private-los/matrix.mjs';
import {main} from '../private-los/run.mjs';

export function primaryArgs(argv) {
  const args=[...argv];
  if(!args.includes('--cases'))args.push('--cases',PROXIMITY_PROGRAMS.flatMap(p=>STAGES.map(s=>`${p}.${s}`)).join(','));
  if(!args.includes('--batches'))args.push('--batches','1,100');
  return args;
}
if(process.argv[1]&&pathToFileURL(resolve(process.argv[1])).href===import.meta.url){
  if(process.argv.includes('--help'))console.log('Proximity defaults: radius 1/2/4 and same-runtime Equality8, five separate stages, actual N1/100. Uses the shared private-los artifact, native reference and runner options.');
  main(primaryArgs(process.argv.slice(2))).catch(error=>{console.error(error.stack??error);process.exitCode=1;});
}
