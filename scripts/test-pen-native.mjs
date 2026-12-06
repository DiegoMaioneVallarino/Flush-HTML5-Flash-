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
 await dispatch({id:'VEC-001',composition:scene,layer,anchors,closed:true,appearance});const before=await geom();assert.equal(before.rows.length,1);assert.equal(before.rows[0].kind,'path');assert.ok(before.rows[0].path.endsWith('Z'));await dispatch({id:'EDT-001'});assert.equal((await geom()).rows.length,0);await dispatch({id:'EDT-002'});assert.deepEqual(await geom(),before);const row=before.rows[0], contour=row.topology.contours[0], vertex=contour.vertices[1].id, segment=contour.segments[0].id;
 await dispatch({id:'VEC-006',composition:scene,entity:row.id,vertex,position:{x:120,y:10}});const moved=await geom();assert.deepEqual(moved.rows[0].topology.contours[0].vertices[1].position,{x:120,y:10});
 await dispatch({id:'VEC-007',composition:scene,entity:row.id,vertex,outgoing:true,position:{x:150,y:30},smooth:true});const curved=await geom();assert.deepEqual(curved.rows[0].topology.contours[0].segments[0].control2,{x:90,y:-10});
 await dispatch({id:'VEC-004',composition:scene,entity:row.id,segment,t:0.5});const split=await geom();assert.equal(split.rows[0].topology.contours[0].vertices.length,4);assert.equal(split.rows[0].topology.contours[0].segments[0].id,segment);
 await dispatch({id:'EDT-001'});assert.deepEqual(await geom(),curved);await dispatch({id:'EDT-002'});assert.deepEqual(await geom(),split);await save();await start('--project');assert.deepEqual(await geom(),split);console.log('PASS native pen/direct selection: create, vertex, tangent, split, identity, undo/redo and reopen');
 // Parametric shapes are persisted in schema 4; conversion retains all path IDs.
 const stroke={...appearance,fill:'None',stroke:{paint:{Solid:{r:0,g:0,b:0,a:1}},width:2,cap:'Butt',join:'Miter'}};
 for(const shape of [{kind:'ellipse'},{kind:'arc',start:30,sweep:-120},{kind:'polygon',sides:5,inner_ratio:.5,corner_radius:3}]) await dispatch({id:'VEC-003',composition:scene,layer,origin:{x:20,y:30},width:100,height:60,radii:[0,0,0,0],shape,appearance:shape.kind==='arc'?stroke:appearance});
 const all=await geom();assert.equal(all.rows.length,4);const ellipse=all.rows[1];assert.equal(ellipse.primitive.shape.kind,'ellipse');assert.equal(all.rows[2].topology.contours[0].closed,false);assert.equal(all.rows[3].topology.contours[0].segments.length,20);
 await dispatch({id:'VEC-017',composition:scene,entity:ellipse.id});const converted=await geom();assert.equal(converted.rows[1].primitive,null);assert.deepEqual(converted.rows[1].topology,ellipse.topology);await dispatch({id:'EDT-001'});assert.deepEqual(await geom(),all);await save();await start('--project');assert.deepEqual(await geom(),all);console.log('PASS native parametric shapes: metadata, arc, rounded star, conversion, undo and reopen');

}finally{bridge?.close();await fs.rm(dir,{recursive:true,force:true});}
