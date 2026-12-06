import {PROTOCOL} from '../../contracts/src/generated.ts';
import type {Id,Revision,Request,Reply,Operation,Result,Query,Command,Projection,Outcome} from '../../contracts/src/generated.ts';
export type Transport = (request:Request)=>Promise<unknown>;
export class BridgeError extends Error {constructor(public readonly code:string,message:string){super(message);this.name='BridgeError';}}
const object=(x:unknown):x is Record<string,unknown>=>typeof x==='object'&&x!==null&&!Array.isArray(x);
const id=(x:unknown):x is Id=>typeof x==='string'&&/^[0-9a-f]{32}$/.test(x)&&!/^[0]+$/.test(x);
const revision=(x:unknown):x is Revision=>typeof x==='string'&&/^(0|[1-9][0-9]{0,19})$/.test(x)&&BigInt(x)<=18446744073709551615n;
const finite=(x:unknown):x is number=>typeof x==='number'&&Number.isFinite(x);
const finiteArray=(x:unknown,n:number)=>Array.isArray(x)&&x.length===n&&x.every(finite);
const geometryRow=(r:unknown)=>object(r)&&id(r.id)&&id(r.layer)&&typeof r.name==='string'&&typeof r.locked==='boolean'&&finite(r.width)&&(r.kind==='path'?r.width>=0:r.width>0)&&finite(r.height)&&(r.kind==='path'?r.height>=0:r.height>0)&&(r.kind===undefined||r.kind==='rectangle'||(r.kind==='path'&&object(r.bounds_origin)&&finite(r.bounds_origin.x)&&finite(r.bounds_origin.y)))&&finiteArray(r.radii,4)&&finiteArray(r.matrix,6)&&object(r.position)&&finite(r.position.x)&&finite(r.position.y)&&(r.fill_rule===undefined||r.fill_rule==='nonzero'||r.fill_rule==='evenodd')&&typeof r.path==='string'&&object(r.appearance);
const exactTime=(v:unknown)=>{if(!object(v)||!Number.isSafeInteger(v.numerator)||!Number.isSafeInteger(v.denominator))return false;const n=Number(v.numerator),d=Number(v.denominator);if(n<0||d<=0||n>1e12||d>1e12)return false;let a=BigInt(n),b=BigInt(d);while(b){const r=a%b;a=b;b=r;}return a===1n;};
const trackRow=(r:unknown)=>object(r)&&id(r.id)&&id(r.entity)&&['Position','Opacity'].includes(String(r.channel))&&Array.isArray(r.keys)&&r.keys.length<=4096&&r.keys.every(k=>object(k)&&id(k.id)&&exactTime(k.time)&&['Linear','Step'].includes(String(k.interpolation))&&object(k.value)&&(r.channel==='Position'?object(k.value.Position)&&finite(k.value.Position.x)&&finite(k.value.Position.y)&&Math.abs(k.value.Position.x)<=1e9&&Math.abs(k.value.Position.y)<=1e9:finite(k.value.Opacity)&&k.value.Opacity>=0&&k.value.Opacity<=1));
const invalid=()=>new BridgeError('invalid_reply','Respuesta incompatible del motor');
function parseReply(raw:unknown,request:Request):Reply {
 if(!object(raw)||raw.protocol!==PROTOCOL||raw.request_id!==request.request_id||!id(raw.session)||!revision(raw.revision)||typeof raw.ok!=='boolean')throw invalid();
 if(raw.ok===false){if(!object(raw.error)||typeof raw.error.code!=='string'||typeof raw.error.message!=='string')throw invalid();return raw as unknown as Reply;}
 if(!object(raw.result)||typeof raw.result.kind!=='string')throw invalid();
 const r=raw.result;switch(r.kind){
  case 'saved':if(r.revision!==raw.revision)throw invalid();break;
  case 'hello':if(!id(r.project)||r.revision!==raw.revision||(r.persistent!==undefined&&typeof r.persistent!=='boolean'))throw invalid();break;
  case 'projection':if(!object(r.projection)||!id(r.projection.project)||r.projection.revision!==raw.revision||!object(r.projection.data)||typeof r.projection.data.kind!=='string')throw invalid();if(r.projection.data.kind==='geometry'&&(!Array.isArray(r.projection.data.rows)||!r.projection.data.rows.every(geometryRow)))throw invalid();if(r.projection.data.kind==='tracks'&&(!Number.isSafeInteger(r.projection.data.total)||Number(r.projection.data.total)<0||Number(r.projection.data.total)>1024||!Array.isArray(r.projection.data.rows)||r.projection.data.rows.length>2||r.projection.data.rows.length>Number(r.projection.data.total)||!r.projection.data.rows.every(trackRow)))throw invalid();break;
  case 'outcome':if(!object(r.outcome)||r.outcome.revision!==raw.revision||typeof r.outcome.command_id!=='string'||!['Committed','NoChange','Validated','HistoryMoved'].includes(String(r.outcome.kind))||!object(r.outcome.changes))throw invalid();break;
  case 'events':if(r.revision!==raw.revision||!Array.isArray(r.events)||!r.events.every(e=>object(e)&&revision(e.revision)))throw invalid();break;
  case 'resync':if(r.revision!==raw.revision)throw invalid();break;
  default:throw invalid();
 }return raw as unknown as Reply;
}
/** One in-flight request per client. No optimistic edits or automatic retries.
 * A transport failure may have happened after a commit: reconnect and query.
 */
export class EngineBridge {
 private session:Id|null=null;private project:Id|null=null;private rev:Revision='0';private busy=false;private counter=0n;
 constructor(private readonly transport:Transport){}
 get connected(){return this.session!==null;}get currentRevision(){return this.rev;}
 private clear(){this.session=null;this.project=null;this.rev='0';}
 private async send(body:Operation):Promise<Result>{
  if(this.busy)throw new BridgeError('busy','Hay una consulta u operación en curso');
  if(body.op!=='hello'&&!this.session)throw new BridgeError('disconnected','Conecta primero');
  this.busy=true;try{
   const request:Request={protocol:PROTOCOL,request_id:(++this.counter).toString(16).padStart(32,'0'),session:body.op==='hello'?null:this.session,body};
   let reply:Reply;try{reply=parseReply(await this.transport(request),request);}catch(e){this.clear();throw e instanceof BridgeError?e:new BridgeError('transport_error',String(e));}
   if(body.op!=='hello'&&reply.session!==this.session){this.clear();throw new BridgeError('session_changed','La sesión del motor cambió');}
   if(body.op!=='hello'&&BigInt(reply.revision)<BigInt(this.rev)){this.clear();throw new BridgeError('stale_reply','Respuesta obsoleta');}
   if(!reply.ok){this.rev=reply.revision;if(reply.error.code==='wrong_session')this.clear();throw new BridgeError(reply.error.code,reply.error.message);}
   const result=reply.result;const expected=body.op==='hello'?'hello':body.op==='query'?'projection':body.op==='dispatch'?'outcome':body.op==='save'?'saved':null;
   if((expected&&result.kind!==expected)||(!expected&&result.kind!=='events'&&result.kind!=='resync')||(body.op==='query'&&result.kind==='projection'&&(result.projection.project!==this.project||result.projection.data.kind!==(body.query.kind==='geometry_at'?'geometry':body.query.kind)))){this.clear();throw invalid();}
   if(result.kind==='hello'){this.session=reply.session;this.project=result.project;}
   this.rev=reply.revision;return result;
  }finally{this.busy=false;}
 }
 async connect(){if(this.busy)throw new BridgeError('busy','Operación en curso');this.clear();const r=await this.send({op:'hello'});if(r.kind!=='hello')throw invalid();return r;}
 async query(query:Query):Promise<Projection>{const r=await this.send({op:'query',query});if(r.kind!=='projection')throw invalid();return r.projection;}
 async dispatch(command:Command,expectedRevision:Revision):Promise<Outcome>{if(!this.project)throw new BridgeError('disconnected','Conecta primero');if(!revision(expectedRevision))throw new BridgeError('invalid_revision','Revisión inválida');const r=await this.send({op:'dispatch',project:this.project,expected_revision:expectedRevision,command});if(r.kind!=='outcome')throw invalid();return r.outcome;}
 async save(expectedRevision:Revision){if(!revision(expectedRevision))throw new BridgeError('invalid_revision','Revisión inválida');const r=await this.send({op:'save',expected_revision:expectedRevision});if(r.kind!=='saved')throw invalid();return r;}
 async eventsSince(after:Revision){if(!revision(after))throw new BridgeError('invalid_revision','Revisión inválida');const r=await this.send({op:'events',after});if(r.kind!=='events'&&r.kind!=='resync')throw invalid();return r;}
}
/** Read-only development endpoint. Not a production desktop transport. */
export function localReadTransport(endpoint='/__engine'):Transport{return localTransport(false,endpoint);}
export function localTransport(write:boolean,endpoint='/__engine'):Transport{return async request=>{
 if(!write&&['dispatch','save'].includes(request.body.op))throw new BridgeError('read_only','El editor de prueba es de solo lectura');
 const abort=new AbortController();const timer=setTimeout(()=>abort.abort(),5000);
 try{const response=await fetch(endpoint,{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(request),signal:abort.signal});if(!response.ok)throw new BridgeError('transport_error',`HTTP ${response.status}`);return await response.json();}finally{clearTimeout(timer);}
};}
