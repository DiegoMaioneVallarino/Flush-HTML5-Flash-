// Lab adapter; not the production renderer. Geometry order is identical on both routes.
import {rectAt} from './scene.mjs';
export function canvasRenderer(canvas,scene){
 const ctx=canvas.getContext('2d',{alpha:false});if(!ctx)throw Error('Canvas2D unavailable');
 return {name:'canvas2d',draw(count,frame,animated){ctx.fillStyle=scene.background;ctx.fillRect(0,0,scene.width,scene.height);for(let i=0;i<count;i++){const r=rectAt(i,frame,animated,scene);ctx.fillStyle=scene.palette[r.color];ctx.fillRect(r.x,r.y,r.w,r.h);}},dispose(){}};
}
const rgb=hex=>[1,3,5].map(i=>parseInt(hex.slice(i,i+2),16)/255);
export async function gpuRenderer(canvas,scene,onLost){
 if(!navigator.gpu)throw Error('navigator.gpu unavailable');
 const adapter=await navigator.gpu.requestAdapter();if(!adapter)throw Error('No WebGPU adapter');
 const device=await adapter.requestDevice();const ctx=canvas.getContext('webgpu');if(!ctx){device.destroy();throw Error('No WebGPU canvas context');}
 const format=navigator.gpu.getPreferredCanvasFormat();ctx.configure({device,format,alphaMode:'opaque'});
 let disposed=false;device.lost.then(info=>{if(!disposed)onLost(info.message||'device lost');});
 const shader=device.createShaderModule({code:`
 struct Out { @builtin(position) pos: vec4f, @location(0) color: vec3f }
 @vertex fn vs(@builtin(vertex_index) v:u32,@location(0) rect:vec4f,@location(1) color:vec3f)->Out {
 let corners=array<vec2f,6>(vec2f(0,0),vec2f(1,0),vec2f(0,1),vec2f(0,1),vec2f(1,0),vec2f(1,1));
 var o:Out; let p=rect.xy+corners[v]*rect.zw; o.pos=vec4f(p.x*2.0-1.0,1.0-p.y*2.0,0,1);o.color=color;return o;
 }
 @fragment fn fs(i:Out)->@location(0) vec4f{return vec4f(i.color,1);}
 `});
 const pipeline=await device.createRenderPipelineAsync({layout:'auto',vertex:{module:shader,entryPoint:'vs',buffers:[{arrayStride:28,stepMode:'instance',attributes:[{shaderLocation:0,offset:0,format:'float32x4'},{shaderLocation:1,offset:16,format:'float32x3'}]}]},fragment:{module:shader,entryPoint:'fs',targets:[{format}]},primitive:{topology:'triangle-list'}}).catch(e=>{device.destroy();throw e;});
 const max=Math.max(...scene.counts),data=new Float32Array(max*7),buffer=device.createBuffer({size:data.byteLength,usage:GPUBufferUsage.VERTEX|GPUBufferUsage.COPY_DST});const colors=scene.palette.map(rgb),bg=rgb(scene.background);
 return {name:'webgpu',adapterInfo:adapter.info?.description||adapter.info?.device||'not exposed',draw(count,frame,animated){
  for(let i=0;i<count;i++){const r=rectAt(i,frame,animated,scene);data.set([r.x/scene.width,r.y/scene.height,r.w/scene.width,r.h/scene.height,...colors[r.color]],i*7);}
  device.queue.writeBuffer(buffer,0,data,0,count*7);const encoder=device.createCommandEncoder();const pass=encoder.beginRenderPass({colorAttachments:[{view:ctx.getCurrentTexture().createView(),clearValue:{r:bg[0],g:bg[1],b:bg[2],a:1},loadOp:'clear',storeOp:'store'}]});pass.setPipeline(pipeline);pass.setVertexBuffer(0,buffer);pass.draw(6,count);pass.end();device.queue.submit([encoder.finish()]);
 },dispose(){disposed=true;buffer.destroy();ctx.unconfigure();device.destroy();}};
}
