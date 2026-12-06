// Native smoke test. Uses only a temporary document; requires compiled bridge_host.
import assert from 'node:assert/strict';import fs from 'node:fs/promises';import os from 'node:os';import path from 'node:path';import {openBridge} from './bridge-process.mjs';
const exe=process.argv[2];if(!exe)throw Error('Provide bridge_host executable');const dir=await fs.mkdtemp(path.join(os.tmpdir(),'loosh-animation-'));const file=path.join(dir,'animation.flush');let bridge,session=null,project,revision='0',seq=0;
async function send(body){const request_id=(++seq).toString(16).padStart(32,'0');const r=await bridge.request({protocol:1,request_id,session,body});assert.equal(r.request_id,request_id);if(session)assert.equal(r.session,session);return r;}
async function good(body){const r=await send(body);assert.equal(r.ok,true,JSON.stringify(r.error));revision=r.revision;return r.result;}
async function start(flag){bridge?.close();bridge=openBridge(exe,[flag,file]);session=null;const r=await send({op:'hello'});assert.equal(r.ok,true,JSON.stringify(r.error));session=r.session;project=r.result.project;revision=r.revision;}
const query=async query=>(await good({op:'query',query})).projection.data,dispatch=command=>good({op:'dispatch',project,expected_revision:revision,command});
const t=(numerator,denominator=1)=>({numerator,denominator});
try{await start('--new-project');const composition=(await query({kind:'summary'})).scenes[0].id;const layer=(await query({kind:'layers',composition,offset:0,limit:1})).rows[0].id;
 await dispatch({id:'VEC-003',composition,layer,origin:{x:10,y:20},width:100,height:60,radii:[0,0,0,0],appearance:{fill:{Solid:{r:1,g:.8,b:.2,a:1}},stroke:{paint:'None',width:0,cap:'Butt',join:'Miter'},opacity:1,blend_mode:'Normal',visible:true}});
 const staticRows=await query({kind:'geometry',composition}),entity=staticRows.rows[0].id;
 const tracks=()=>query({kind:'tracks',composition,offset:0,limit:2}),at=time=>query({kind:'geometry_at',composition,time});
 await dispatch({id:'TIM-013',composition,action:{kind:'create',entity,channel:'Position'}});const track=(await tracks()).rows[0].id;
 for(const [time,x] of [[t(0),10],[t(1),110]])await dispatch({id:'ANI-001',composition,track,time,value:{Position:{x,y:20}}});
 const original=await tracks(),key=original.rows[0].keys[0].id;assert.equal((await at(t(1,2))).rows[0].matrix[4],60);assert.deepEqual(await query({kind:'geometry',composition}),staticRows);
 const rev=revision;const collision=await send({op:'dispatch',project,expected_revision:revision,command:{id:'ANI-003',composition,track,key,time:t(1)}});assert.equal(collision.ok,false);assert.equal(collision.revision,rev);
 await dispatch({id:'ANI-007',composition,track,key,interpolation:'Step'});assert.equal((await at(t(1,2))).rows[0].matrix[4],10);await dispatch({id:'EDT-001'});assert.deepEqual(await tracks(),original);await dispatch({id:'EDT-002'});assert.equal((await at(t(1,2))).rows[0].matrix[4],10);await dispatch({id:'EDT-001'});
 await good({op:'save',expected_revision:revision});const expected=await at(t(1,2));await start('--project');assert.deepEqual(await tracks(),original);assert.deepEqual(await at(t(1,2)),expected);console.log('PASS native animation: rational sampling, key IDs, collision, undo/redo, save and reopen');
}finally{bridge?.close();await fs.rm(dir,{recursive:true,force:true});}
