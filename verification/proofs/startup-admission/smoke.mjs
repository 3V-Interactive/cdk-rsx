// Diagnostic only. No application/proof qualification is inferred.
import {spawn} from 'node:child_process';
import {once} from 'node:events';
import {readFile,writeFile,mkdir} from 'node:fs/promises';
import {openSync,closeSync} from 'node:fs';
import {resolve,join} from 'node:path';
import {pathToFileURL} from 'node:url';
import {createRequire} from 'node:module';
import {setTimeout as delay} from 'node:timers/promises';
const [source,launcher,output,shortState]=process.argv.slice(2).map(value=>resolve(value));
const require=createRequire(join(source,'tests/pocketic/package.json'));
const {PocketIc}=await import(pathToFileURL(require.resolve('@dfinity/pic')));
const {instanceOptions}=await import(pathToFileURL(join(source,'tests/pocketic/session.mjs')));
await mkdir(output,{recursive:false});
const state=shortState??output;
if(state!==output)await mkdir(state,{recursive:false});
const portFile=join(state,'port');
const stdout=openSync(join(output,'server.stdout'),'w'),stderr=openSync(join(output,'server-launch.stderr'),'w');
const command=[launcher,'--ip-addr','127.0.0.1','--port-file',portFile,'--log-levels','pocket_ic_server=error,tower_http=error,axum::rejection=error'];
const env={...process.env,TMPDIR:state,TMP:state,TEMP:state};
delete env.RRT_PIC_SERVER_URL;env.RRT_PIC_STATE_DIR=state;
for(const key of ['NODE_OPTIONS','NODE_PATH','NODE_COMPILE_CACHE','NODE_V8_COVERAGE','LD_LIBRARY_PATH','LD_PRELOAD','LD_AUDIT'])delete env[key];
const child=spawn(command[0],command.slice(1),{env,stdio:['ignore',stdout,stderr]});
closeSync(stdout);closeSync(stderr);
let pic,created=false,deleted=false,error;
try {
  const deadline=Date.now()+90000;let port;
  while(!port) {
    if(child.exitCode!==null || child.signalCode!==null)throw Error('owned server exited before port publication');
    try{port=Number(await readFile(portFile,'utf8'))}catch(e){if(e.code!=='ENOENT')throw e;}
    if(Date.now()>=deadline)throw Error('normal startup cap reached');
    if(!port)await delay(100);
  }
  console.log('OWNED_SERVER_READY',port);
  pic=await PocketIc.create(`http://127.0.0.1:${port}`,instanceOptions(1,120000));
  created=true;console.log('OWNED_INSTANCE_CREATED');
  await pic.tearDown();deleted=true;console.log('OWNED_INSTANCE_DELETED');
} catch(e) {error=String(e.stack??e);console.error(error);process.exitCode=1;}
finally {
  if(child.exitCode===null && child.signalCode===null) {
    const exited=once(child,'exit');child.kill('SIGTERM');
    const force=setTimeout(()=>child.kill('SIGKILL'),2000);
    try{await exited}finally{clearTimeout(force);}
  }
  await writeFile(join(output,'diagnostic.json'),JSON.stringify({scope:'DIAGNOSTIC_ONLY',command,
    environment:{RRT_PIC_SERVER_URL:env.RRT_PIC_SERVER_URL??null,RRT_PIC_STATE_DIR:env.RRT_PIC_STATE_DIR,
      LD_LIBRARY_PATH:env.LD_LIBRARY_PATH??null},created,deleted,error:error??null,
    serverPid:child.pid,state,serverExit:child.exitCode,serverSignal:child.signalCode},null,2)+'\n');
}
