import {spawn} from 'node:child_process';
import path from 'node:path';
/** Explicit executable supplied by developer. No shell, no external network. */
export function openBridge(executable,args=['--read-only']){
 const child=spawn(path.resolve(executable),args,{stdio:['pipe','pipe','inherit'],windowsHide:true});
 let pending=null,buffer='',dead=false;
 const stop=(error)=>{dead=true;if(pending){clearTimeout(pending.timer);pending.reject(error);pending=null;}child.kill();};
 child.on('error',stop);child.on('exit',()=>stop(Error('Engine process exited')));child.stdin.on('error',stop);
 child.stdout.setEncoding('utf8');child.stdout.on('data',chunk=>{
  buffer+=chunk;if(Buffer.byteLength(buffer)>4*1024*1024){stop(Error('Engine response too large'));return;}
  const at=buffer.indexOf('\n');if(at<0)return;
  const line=buffer.slice(0,at);buffer=buffer.slice(at+1);if(!pending||buffer.length){stop(Error('Unexpected engine response'));return;}
  const p=pending;pending=null;clearTimeout(p.timer);try{p.resolve(JSON.parse(line));}catch(e){p.reject(e);stop(e);}
 });
 return {request(frame){return new Promise((resolve,reject)=>{
  if(dead)return reject(Error('Engine unavailable'));if(pending)return reject(Error('Engine busy'));
  const payload=JSON.stringify(frame)+'\n';if(Buffer.byteLength(payload)>256*1024)return reject(Error('Request too large'));
  pending={resolve,reject,timer:setTimeout(()=>stop(Error('Engine timeout')),4000)};child.stdin.write(payload);
 });},close(){stop(Error('Engine closed'));}};
}
export async function handleBridge(req,res,bridge,port,write=false){
 const host=req.headers.host;const allowedHost=host===`127.0.0.1:${port}`||host===`localhost:${port}`;
 if(!bridge||req.method!=='POST'||!allowedHost||req.headers.origin!==`http://${host}`||req.headers['content-type']!=='application/json'){res.writeHead(bridge?403:404);return res.end();}
 try{let bytes=0;const chunks=[];for await(const chunk of req){bytes+=chunk.length;if(bytes>256*1024){res.writeHead(413);res.end();return;}chunks.push(chunk);}
 const frame=JSON.parse(Buffer.concat(chunks).toString('utf8'));if(!(['hello','query','events'].includes(frame?.body?.op)||(write&&frame?.body?.op==='save'&&Object.keys(frame.body).every(k=>['op','expected_revision'].includes(k))&&typeof frame.body.expected_revision==='string')||(write&&frame?.body?.op==='dispatch'&&['APP-004','APP-003','APP-002','VEC-001','VEC-009','VEC-015','VEC-016','VEC-017','VEC-004','VEC-006','VEC-007','VEC-003','EDT-001','EDT-002','TRF-001','TRF-002','TRF-003','TRF-004','TRF-005','HIE-002','HIE-003','TRF-011','TIM-013','ANI-001','ANI-002','ANI-003','ANI-004','ANI-007'].includes(frame?.body?.command?.id)))){res.writeHead(403);return res.end();}
 const reply=await bridge.request(frame);res.writeHead(200,{'Content-Type':'application/json','Cache-Control':'no-store','X-Content-Type-Options':'nosniff'});res.end(JSON.stringify(reply));
 }catch{if(!res.headersSent)res.writeHead(503);res.end();}
}
