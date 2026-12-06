// Actual Rust fixture integration. Requires the explicitly compiled executable.
import assert from 'node:assert/strict';
import {openBridge} from './bridge-process.mjs';
const binary=process.argv[2];if(!binary)throw Error('Provide path to bridge_host executable');
const bridge=openBridge(binary,[]);let session=null,project,scene,entity,revision='0',seq=0;
async function send(body){const request_id=(++seq).toString(16).padStart(32,'0');const r=await bridge.request({protocol:1,request_id,session,body});assert.equal(r.request_id,request_id);assert.equal(r.protocol,1);if(session)assert.equal(r.session,session);return r;}
async function good(body){const r=await send(body);assert.equal(r.ok,true,JSON.stringify(r.error));revision=r.revision;return r.result;}
try{const h=await send({op:'hello'});assert.equal(h.ok,true);session=h.session;project=h.result.project;
 const p=await good({op:'query',query:{kind:'summary'}});scene=p.projection.data.scenes[0].id;
 const l=await good({op:'query',query:{kind:'layers',composition:scene,offset:0,limit:10}});assert.equal(l.projection.data.total,1);
 const e=await good({op:'query',query:{kind:'entities',composition:scene,offset:0,limit:10}});entity=e.projection.data.rows[0].id;
 const inspect=()=>good({op:'query',query:{kind:'inspector',composition:scene,entity}});
 assert.equal((await inspect()).projection.data.transform.position.x,0);
 const cmd={id:'TRF-001',targets:[{root:scene,entity,instance_path:[]}],delta:{x:25,y:0},space:'scene'};
 const dispatch=(command,expected_revision=revision)=>good({op:'dispatch',project,expected_revision,command});
 await dispatch(cmd);assert.equal(revision,'1');assert.equal((await inspect()).projection.data.transform.position.x,25);
 const stale=await send({op:'dispatch',project,expected_revision:'0',command:cmd});assert.equal(stale.ok,false);assert.equal(stale.error.code,'stale_revision');
 await dispatch({id:'EDT-001'});assert.equal((await inspect()).projection.data.transform.position.x,0);
 await dispatch({id:'EDT-002'});assert.equal((await inspect()).projection.data.transform.position.x,25);
 const history=await good({op:'query',query:{kind:'history'}});assert.equal(history.projection.data.rows.length,1);assert.equal(history.projection.data.cursor,1);
 const events=await good({op:'events',after:'0'});assert.deepEqual(events.events.map(e=>e.revision),['1','2','3']);
 const layer=l.projection.data.rows[0].id;const geom=()=>good({op:'query',query:{kind:'geometry',composition:scene}});
 const rect={id:'VEC-003',composition:scene,layer,origin:{x:30,y:40},width:100,height:60,radii:[8,8,8,8],appearance:{fill:{Solid:{r:1,g:.8,b:.2,a:1}},stroke:{paint:'None',width:0,cap:'Butt',join:'Miter'},opacity:1,blend_mode:'Normal',visible:true}};
 assert.equal((await geom()).projection.data.rows.length,0);await dispatch(rect);const first=(await geom()).projection.data.rows[0];assert.equal(first.matrix[4],30);assert.equal(first.matrix[5],40);assert.match(first.path,/^M /);await dispatch({id:'EDT-001'});assert.equal((await geom()).projection.data.rows.length,0);await dispatch({id:'EDT-002'});assert.deepEqual((await geom()).projection.data.rows[0],first);
 assert.equal(first.width,100);assert.equal(first.height,60);assert.deepEqual(first.radii,[8,8,8,8]);assert.equal(first.locked,false);assert.equal(first.layer,layer);assert.deepEqual(first.position,{x:30,y:40});await dispatch({...rect,origin:{x:200,y:100}});const before=(await geom()).projection.data.rows;await dispatch({id:'TRF-001',targets:before.map(r=>({root:scene,entity:r.id,instance_path:[]})),delta:{x:15,y:-10},space:'scene'});const after=(await geom()).projection.data.rows;assert.deepEqual(after.map(r=>r.position),before.map(r=>({x:r.position.x+15,y:r.position.y-10})));await dispatch({id:'EDT-001'});assert.deepEqual((await geom()).projection.data.rows,before);await dispatch({id:'EDT-002'});assert.deepEqual((await geom()).projection.data.rows,after);console.log('PASS: native multi-object translation, one undo and exact redo.');
 const target=id=>({root:scene,entity:id,instance_path:[]});const groupTargets=after.map(r=>target(r.id));
 await dispatch({id:'HIE-002',targets:groupTargets,name:'Group smoke'});
 const tree=async()=> (await good({op:'query',query:{kind:'entities',composition:scene,offset:0,limit:256}})).projection.data.rows;
 const grouped=await tree(),group=grouped.find(r=>r.kind==='Group'&&r.name==='Group smoke');assert.ok(group);assert.ok(groupTargets.every(t=>grouped.find(r=>r.id===t.entity).parent===group.id));assert.deepEqual((await geom()).projection.data.rows,after);
 await dispatch({id:'TRF-011',targets:[groupTargets[0]],parent:null,preserveWorld:true});const moved=await tree();assert.equal(moved.find(r=>r.id===groupTargets[0].entity).parent,null);for(const r of (await geom()).projection.data.rows)assert.deepEqual(r.matrix,after.find(x=>x.id===r.id).matrix);
 await dispatch({id:'EDT-001'});assert.deepEqual(await tree(),grouped);await dispatch({id:'HIE-003',targets:[target(group.id)]});assert.deepEqual((await geom()).projection.data.rows,after);await dispatch({id:'EDT-001'});assert.deepEqual(await tree(),grouped);await dispatch({id:'EDT-002'});assert.ok(!(await tree()).some(r=>r.id===group.id));console.log('PASS: native group, reparent, ungroup and exact history.');
 const original=(await geom()).projection.data.rows;const selectedTarget=[target(original[0].id)],pivot={x:10,y:20};
 const approx=(a,b)=>{assert.equal(a.length,b.length);for(let i=0;i<a.length;i++)assert.ok(Math.abs(a[i]-b[i])<1e-8,`${a[i]} != ${b[i]}`);};
 const getRow=async()=> (await geom()).projection.data.rows.find(r=>r.id===original[0].id);
 for(const cmd of [{id:'TRF-002',targets:selectedTarget,angle:Math.PI/2,pivot,space:'scene'},{id:'TRF-003',targets:selectedTarget,factors:{x:-2,y:0.5},pivot,space:'scene'},{id:'TRF-004',targets:selectedTarget,angles:{x:0.2,y:0},pivot,space:'scene'},{id:'TRF-005',targets:selectedTarget,pivot:{x:15,y:25},space:'scene',preserveAppearance:true}]){const before=await getRow();await dispatch(cmd);const after=await getRow();if(cmd.id==='TRF-005')approx(before.matrix,after.matrix);else assert.notDeepEqual(before.matrix,after.matrix);await dispatch({id:'EDT-001'});assert.deepEqual(await getRow(),before);await dispatch({id:'EDT-002'});assert.deepEqual(await getRow(),after);}
 console.log('PASS: native rotation, scale, shear, pivot and exact history.');
 console.log('PASS: rectangle creation, native geometry projection, undo and exact redo.');
 console.log('PASS: native fixture bridge hello, five projections, translate, stale rejection, undo/redo and revision events.');
}finally{bridge.close();}
