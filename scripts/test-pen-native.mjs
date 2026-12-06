// Real native E2E: creates only an isolated temp directory; never touches user files.
import assert from 'node:assert/strict';import fs from 'node:fs/promises';import os from 'node:os';import path from 'node:path';import {openBridge} from './bridge-process.mjs';
const exe=process.argv[2];if(!exe)throw Error('Provide bridge_host executable');
const dir=await fs.mkdtemp(path.join(os.tmpdir(),'loosh-persist-'));const file=path.join(dir,'test.flush');let bridge,session,project,revision,seq=0;
async function send(body){const request_id=(++seq).toString(16).padStart(32,'0');const r=await bridge.request({protocol:1,request_id,session,body});assert.equal(r.request_id,request_id);if(session)assert.equal(r.session,session);return r;}
async function good(body){const r=await send(body);assert.equal(r.ok,true,JSON.stringify(r.error));revision=r.revision;return r.result;}
async function start(flag,filename=file,readonly=false){bridge?.close();bridge=openBridge(exe,[flag,filename,...(readonly?['--read-only']:[])]);session=null;const h=await send({op:'hello'});assert.equal(h.ok,true,JSON.stringify(h.error));assert.equal(h.result.persistent,true);session=h.session;project=h.result.project;revision=h.revision;}
const query=async q=>(await good({op:'query',query:q})).projection.data;
const dispatch=command=>good({op:'dispatch',project,expected_revision:revision,command});
const save=()=>good({op:'save',expected_revision:revision});
try{await start('--new-project');const scene=(await query({kind:'summary'})).scenes[0].id;const layer=(await query({kind:'layers',composition:scene,offset:0,limit:256})).rows[0].id;const geom=()=>query({kind:'geometry',composition:scene});
 const anchors=[{x:30,y:40},{x:130,y:40},{x:80,y:120}].map(p=>({position:p,incoming:p,outgoing:p}));const appearance={fill:{Solid:{r:1,g:0,b:0,a:1}},stroke:{paint:'None',width:0,cap:'Butt',join:'Miter'},opacity:1,blend_mode:'Normal',visible:true};
 await dispatch({id:'VEC-001',composition:scene,layer,anchors,closed:true,appearance});const before=await geom();assert.equal(before.rows.length,1);assert.equal(before.rows[0].kind,'path');assert.ok(before.rows[0].path.endsWith('Z'));await dispatch({id:'EDT-001'});assert.equal((await geom()).rows.length,0);await dispatch({id:'EDT-002'});assert.deepEqual(await geom(),before);await save();await start('--project');assert.deepEqual(await geom(),before);console.log('PASS native pen: create, projection, undo/redo and reopen');
}finally{bridge?.close();await fs.rm(dir,{recursive:true,force:true});}
