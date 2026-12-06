import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import {createRequire} from 'node:module';
import {execFileSync} from 'node:child_process';
const require=createRequire(import.meta.url);const ts=require('../tools/typescript/typescript.cjs');
const source=new URL('../packages/engine-bridge/src/index.ts',import.meta.url);
const schema=new URL('../packages/contracts/src/generated.ts',import.meta.url);
const load=(url,imports={})=>{const m={exports:{}};const compiled=ts.transpileModule(fs.readFileSync(url,'utf8'),{compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022},reportDiagnostics:true});assert.equal(compiled.diagnostics.length,0);new Function('require','module','exports',compiled.outputText)(p=>{assert.ok(Object.hasOwn(imports,p),p);return imports[p]},m,m.exports);return m.exports;};
const {EngineBridge,BridgeError,localReadTransport}=load(source,{'../../contracts/src/generated.ts':load(schema)});
const session='00000000000000000000000000000001',project='00000000000000000000000000000063';
const response=(q,result,revision='0',s=session)=>({protocol:1,request_id:q.request_id,session:s,revision,ok:true,result});
const hello=q=>response(q,{kind:'hello',project,revision:'0'});
const summary=(q,revision='0')=>response(q,{kind:'projection',projection:{project,revision,data:{kind:'summary',name:'Fixture',scenes:[]}}},revision);
test('Rust wire schema and generated TS agree byte for byte; nine inventory routes',()=>{execFileSync(process.execPath,['scripts/generate-contracts.mjs','--check']);const inventory=fs.readFileSync(new URL('../docs/PROJECT_STRUCTURE.md',import.meta.url),'utf8');for(const p of ['engine/crates/flush-engine/Cargo.toml','engine/crates/flush-engine/src/lib.rs','engine/crates/flush-engine/src/session.rs','engine/crates/flush-engine/src/query.rs','packages/contracts/src/generated.ts','packages/contracts/package.json','packages/engine-bridge/src/index.ts','packages/engine-bridge/package.json','docs/api/commands.md']){assert.ok(inventory.includes('`'+p+'`'),p);assert.ok(fs.existsSync(new URL('../'+p,import.meta.url)),p);}});
test('handshake, query and 64-bit revision preserve exact strings',async()=>{const big='18446744073709551614';const b=new EngineBridge(async q=>q.body.op==='hello'?hello(q):summary(q,big));await b.connect();const p=await b.query({kind:'summary'});assert.equal(p.revision,big);assert.equal(b.currentRevision,big);assert.equal(b.connected,true);});
test('reject wrong request, session, query and stale replies',async()=>{for(const transform of [r=>({...r,request_id:'0'}),r=>({...r,session:project}),r=>({...r,result:{kind:'projection',projection:{project,revision:'0',data:{kind:'history'}}}})]){const b=new EngineBridge(async q=>q.body.op==='hello'?hello(q):transform(summary(q)));await b.connect();await assert.rejects(b.query({kind:'summary'}),BridgeError);assert.equal(b.connected,false);}let n=0;const b=new EngineBridge(async q=>q.body.op==='hello'?hello(q):summary(q,n++?'1':'2'));await b.connect();await b.query({kind:'summary'});await assert.rejects(b.query({kind:'summary'}),{code:'stale_reply'});});
test('one in-flight request; stale revision error is not retried',async()=>{let release;let n=0;const b=new EngineBridge(async q=>{n++;if(q.body.op==='hello')return hello(q);if(q.body.op==='query')return new Promise(r=>{release=()=>r(summary(q));});assert.equal(q.body.expected_revision,'0');return {protocol:1,request_id:q.request_id,session,revision:'1',ok:false,error:{code:'stale_revision',message:'stale'}};});await b.connect();const read=b.query({kind:'summary'});await assert.rejects(b.query({kind:'summary'}),{code:'busy'});release();await read;await assert.rejects(b.dispatch({id:'EDT-001'},'0'),{code:'stale_revision'});assert.equal(n,3);assert.equal(b.currentRevision,'1');});
test('lost dispatch reply disconnects, never retries',async()=>{let n=0;const b=new EngineBridge(async q=>{n++;if(q.body.op==='hello')return hello(q);throw Error('lost');});await b.connect();await assert.rejects(b.dispatch({id:'EDT-001'},'0'),{code:'transport_error'});assert.equal(b.connected,false);await assert.rejects(b.dispatch({id:'EDT-001'},'0'),{code:'disconnected'});assert.equal(n,2);});
test('event gap surfaced and read-only adapter rejects writes without fetch',async()=>{const b=new EngineBridge(async q=>q.body.op==='hello'?hello(q):response(q,{kind:'resync',revision:'130'},'130'));await b.connect();assert.deepEqual(await b.eventsSince('0'),{kind:'resync',revision:'130'});await assert.rejects(localReadTransport()({body:{op:'dispatch'}}),{code:'read_only'});});

import {openBridge,handleBridge} from './bridge-process.mjs';
import os from 'node:os';import path from 'node:path';import http from 'node:http';
test('process adapter and loopback HTTP read-only boundary with test double',async()=>{
 const dir=fs.mkdtempSync(path.join(os.tmpdir(),'loosh-bridge-'));const file=path.join(dir,'echo.mjs');
 fs.writeFileSync(file,`import readline from 'node:readline';for await(const line of readline.createInterface({input:process.stdin})){const q=JSON.parse(line);console.log(JSON.stringify({request_id:q.request_id,body:q.body}));}`);
 const child=openBridge(process.execPath,[file]);let server;
 try{const req={request_id:'1',body:{op:'hello'}};assert.deepEqual(await child.request(req),req);
  server=http.createServer((req,res)=>handleBridge(req,res,child,server.address().port));await new Promise(r=>server.listen(0,'127.0.0.1',r));const base=`http://127.0.0.1:${server.address().port}`;
  const call=(body,origin=base)=>fetch(base,{method:'POST',headers:{Origin:origin,'Content-Type':'application/json'},body:JSON.stringify(body)});
  const reply=await call(req);assert.equal(reply.status,200);assert.deepEqual(await reply.json(),req);
  assert.equal((await call(req,'https://example.com')).status,403);assert.equal((await call({body:{op:'dispatch'}})).status,403);
  assert.equal((await fetch(base)).status,403);
 }finally{child.close();if(server)await new Promise(r=>server.close(r));fs.rmSync(dir,{recursive:true,force:true});}
});
test('geometry projection rejects obsolete host row without selection metadata',async()=>{const b=new EngineBridge(async q=>q.body.op==='hello'?hello(q):response(q,{kind:'projection',projection:{project,revision:'0',data:{kind:'geometry',rows:[{id:project,path:'M 0 0',matrix:[1,0,0,1,0,0],appearance:{}}]}}}));await b.connect();await assert.rejects(b.query({kind:'geometry',composition:project}),{code:'invalid_reply'});assert.equal(b.connected,false);});
