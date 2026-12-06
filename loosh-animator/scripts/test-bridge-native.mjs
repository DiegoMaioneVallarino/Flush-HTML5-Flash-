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
 console.log('PASS: native fixture bridge hello, five projections, translate, stale rejection, undo/redo and revision events.');
}finally{bridge.close();}
