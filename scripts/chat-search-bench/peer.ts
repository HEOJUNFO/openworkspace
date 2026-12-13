import assert from 'node:assert/strict';
import { fork, type ChildProcess } from 'node:child_process';
import { once } from 'node:events';
import { createServer } from 'node:http';
import { join } from 'node:path';
import { readFileSync } from 'node:fs';
import { writeNodeFile } from '../../platform/server-core/src/cluster/node-file.ts';

const dir=process.env.LAB!;
const secret=readFileSync(join(dir,'secret'),'utf8');
const children=new Map<string,ChildProcess>();
async function stop(name:string){
  const child=children.get(name);
  if(child && child.exitCode===null && !child.signalCode){
    const done=once(child,'exit');
    child.kill('SIGKILL');
    await done;
  }
  children.delete(name);
}
let done=false,generation=0;
async function action({op,name,node}:{op:string,name:string,node:ReturnType<typeof JSON.parse>}){
  if(op==='ping')return 'ready';
  if(op==='end'||op==='reset'){
    await Promise.all([...children.keys()].map(stop));
    generation++;done=op==='end';
    return 'stopped';
  }
  assert.ok(['api-b','search-b'].includes(name));
  const role=name==='api-b'?'api':'search';
  if(op==='stop'){await stop(name);return 'stopped'}
  if(op==='start'){
    const data=join(dir,'cluster-'+process.env.GITHUB_RUN_ID+'-'+generation,name);
    assert.equal(node.name,name);
    assert.deepEqual(node.roles,[role]);
    assert.ok(!children.has(name));
    writeNodeFile(data,node);
    const child=fork(role==='api'?'scripts/chat-search-bench/api.ts':'apps/api/src/main.ts',[],{
      env:{PATH:process.env.PATH,WORKSPACE_DATA:data,WORKSPACE_ROLES:role,
      WORKSPACE_MODULES:'organization,authorization,admin,files,drive,chat',HOST:'127.0.0.1',PORT:role==='api'?'27146':'27148'},
      stdio:['ignore','ignore','inherit','ipc']
    });
    children.set(name,child);
    const ready=once(child,'message',{signal:AbortSignal.timeout(90000)});
    const exit=once(child,'exit').then(()=>{throw Error('start failed')});
    assert.equal((await Promise.race([ready,exit]))[0],'ready');
    console.log('ready peer '+name);
    return 'ready';
  }
  const child=children.get(name);
  assert.ok(child&&child.connected&&role==='api'&&(op==='begin'||op==='finish'));
  const next=once(child,'message',{signal:AbortSignal.timeout(20000)});
  child.send(op);
  return (await next)[0];
}
const http=createServer(async(req,res)=>{
  try{
    assert.equal(req.method,'POST');
    if(req.headers.authorization!==secret){res.writeHead(403);res.end();return}
    let body='';for await(const part of req){body+=part;assert.ok(body.length<200000)}
    const result=await action(JSON.parse(body));
    res.setHeader('content-type','application/json');res.end(JSON.stringify(result));
    if(done)http.close(()=>process.exit(0));
  }catch(e){console.error('Peer request failed',e instanceof Error?e.name:'unknown');res.writeHead(500);res.end()}
});
http.listen(27144,'127.0.0.1',()=>console.log('ready peer'));

