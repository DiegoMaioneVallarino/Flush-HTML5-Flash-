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
try{await start('--new-project');const initial=project;const scene=(await query({kind:'summary'})).scenes[0].id;const layer=(await query({kind:'layers',composition:scene,offset:0,limit:256})).rows[0].id;const geom=()=>query({kind:'geometry',composition:scene});
 const rect={id:'VEC-003',composition:scene,layer,origin:{x:30,y:40},width:100,height:60,radii:[8,8,8,8],appearance:{fill:{Solid:{r:1,g:0,b:0,a:1}},stroke:{paint:'None',width:0,cap:'Butt',join:'Miter'},opacity:1,blend_mode:'Normal',visible:true}};
 await dispatch(rect);const before=await geom();assert.equal(before.rows.length,1);await save();const entity=before.rows[0].id;
 await dispatch({id:'TRF-001',targets:[{root:scene,entity,instance_path:[]}],delta:{x:25,y:-5},space:'scene'});const after=await geom();assert.equal(after.rows[0].position.x,before.rows[0].position.x+25);assert.equal((await send({op:'save',expected_revision:'0'})).ok,false);await save();assert.equal((await fs.readFile(file)).subarray(0,4).toString('hex'),'504b0304');
 await start('--project');assert.equal(project,initial);assert.deepEqual(await geom(),after);assert.equal((await query({kind:'history'})).rows.length,0);
 // A new allocation after reopen cannot reuse the previous entity ID.
 await dispatch(rect);assert.equal((await geom()).rows.length,2);assert.notEqual((await geom()).rows[1].id,entity);
 // Conflict against changed file: the original is not overwritten by the host.
 const backup=await fs.readFile(file+'.bak');await fs.writeFile(file,backup);const rejected=await send({op:'save',expected_revision:revision});assert.equal(rejected.ok,false);assert.equal(rejected.error.code,'persistence_error');assert.deepEqual(await fs.readFile(file),backup);
 await start('--project',file,true);assert.deepEqual(await geom(),before);assert.equal((await send({op:'save',expected_revision:revision})).ok,false);
 console.log('PASS native persistence: save, reload, identity, history reset, backup, revision and conflict');
}finally{bridge?.close();await fs.rm(dir,{recursive:true,force:true});}
