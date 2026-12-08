import type {Color,Appearance,Command,Id,Vec2} from '../../../../packages/contracts/src/generated.ts';
import {penPath,type PenAnchor,MAX_ANCHORS} from './T09-pen.ts';
export type Sample=Vec2 & {pressure:number};
export type PencilOptions={size:number;smooth:number;simplify:number;color?:Color};
export type StrokeDraft={anchors:PenAnchor[];closed:boolean;appearance:Appearance};
export const defaultPencilOptions:PencilOptions={size:12,smooth:30,simplify:10};
export const MAX_SAMPLES=4096;
const valid=(p:Vec2)=>Number.isFinite(p.x)&&Number.isFinite(p.y)&&Math.abs(p.x)<=1e9&&Math.abs(p.y)<=1e9;
const dist=(a:Vec2,b:Vec2)=>Math.hypot(a.x-b.x,a.y-b.y);
const clamp=(v:number,a:number,b:number)=>Math.max(a,Math.min(b,v));
export function sample(point:Vec2,pointerType:string,pressure:number,previous?:Sample):Sample|null{
 if(!valid(point))return null;
 // Pointerup on pen reports zero after release, not the last contact pressure.
 const p=pointerType==='pen'&&Number.isFinite(pressure)?clamp(pressure,0,1):1;
 return {...point,pressure:p===0&&previous?previous.pressure:p};
}
/** Mutates only the transient gesture buffer. False means budget exhausted. */
export function appendSample(out:Sample[],p:Sample,minDistance:number):boolean{
 if(!valid(p)||!Number.isFinite(p.pressure)||!Number.isFinite(minDistance)||minDistance<0)return false;
 const last=out[out.length-1];if(last&&dist(last,p)===0)return true;
 if(last&&dist(last,p)<minDistance&&Math.abs(last.pressure-p.pressure)<.04)return true;
 if(out.length>=MAX_SAMPLES)return false;out.push({...p,pressure:clamp(p.pressure,0,1)});return true;
}
export function validOptions(o:PencilOptions):boolean{return Number.isFinite(o.size)&&o.size>=1&&o.size<=500&&[o.smooth,o.simplify].every(x=>Number.isFinite(x)&&x>=0&&x<=100);}
/** One symmetric smoothing pass, fixed endpoints. RDP also preserves pressure variation. */
export function processSamples(input:Sample[],o:PencilOptions,pressure=false):Sample[]{
 if(!validOptions(o)||input.length>MAX_SAMPLES||input.some(p=>!valid(p)||!Number.isFinite(p.pressure)||p.pressure<0||p.pressure>1))return [];
 const clean=input.filter((p,i)=>i===0||dist(p,input[i-1])>1e-9);const k=o.smooth/100*.25;
 const points=clean.map((p,i)=>i===0||i===clean.length-1?{...p}:{x:p.x*(1-2*k)+k*(clean[i-1].x+clean[i+1].x),y:p.y*(1-2*k)+k*(clean[i-1].y+clean[i+1].y),pressure:p.pressure});
 if(points.length<3||o.simplify===0)return points;
 const tolerance=o.simplify/100*Math.max(1,o.size*.5), keep=new Set([0,points.length-1]),stack=[[0,points.length-1]];
 while(stack.length){const [a,b]=stack.pop()!;const p=points[a],q=points[b],dx=q.x-p.x,dy=q.y-p.y,l=dx*dx+dy*dy;let best=1,index=-1;
 for(let i=a+1;i<b;i++){const z=points[i],t=l?clamp(((z.x-p.x)*dx+(z.y-p.y)*dy)/l,0,1):0;const error=Math.max(dist(z,{x:p.x+t*dx,y:p.y+t*dy})/tolerance,pressure?Math.abs(z.pressure-(p.pressure+(q.pressure-p.pressure)*t))/.035:0);if(error>best){best=error;index=i;}}
 if(index>=0){keep.add(index);stack.push([a,index],[index,b]);}}
 return points.filter((_,i)=>keep.has(i));
}
export function pointAnchors(points:Vec2[]):PenAnchor[]{return points.map(p=>({position:{x:p.x,y:p.y},incoming:{x:p.x,y:p.y},outgoing:{x:p.x,y:p.y}}));}
export function pencilDraft(input:Sample[],o:PencilOptions):StrokeDraft|null{
 const p=processSamples(input,o);if(p.length<2||p.length>MAX_ANCHORS)return null;
 const anchors=pointAnchors(p),k=o.smooth/100/6;
 for(let i=0;i<p.length;i++){const a=p[Math.max(0,i-1)],b=p[Math.min(p.length-1,i+1)],dx=(b.x-a.x)*k,dy=(b.y-a.y)*k;anchors[i].incoming={x:p[i].x-dx,y:p[i].y-dy};anchors[i].outgoing={x:p[i].x+dx,y:p[i].y+dy};}
 return {anchors,closed:false,appearance:{fill:'None',stroke:{paint:{Solid:{...(o.color??{r:.16,g:.14,b:.09,a:1})}},width:o.size,cap:'Round',join:'Round'},opacity:1,blend_mode:'Normal',visible:true}};
}
export function strokeCommand(composition:Id,layer:Id,d:StrokeDraft):Command|null{
 if(d.anchors.length<(d.closed?3:2)||d.anchors.length>MAX_ANCHORS||d.anchors.some(a=>![a.position,a.incoming,a.outgoing].every(valid)))return null;
 return {id:'VEC-001',composition,layer,anchors:d.anchors,closed:d.closed,appearance:d.appearance};
}
export function strokePath(d:StrokeDraft):string{return penPath(d.anchors,d.closed);}
