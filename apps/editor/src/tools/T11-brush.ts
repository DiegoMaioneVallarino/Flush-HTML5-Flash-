import type {Vec2} from '../../../../packages/contracts/src/generated.ts';
import {MAX_ANCHORS} from './T09-pen.ts';
import {processSamples,pointAnchors,validOptions,type PencilOptions,type Sample,type StrokeDraft} from './T10-pencil.ts';
export type BrushOptions=PencilOptions & {kind:'Vector'|'Raster';pressure:boolean};
export const defaultBrushOptions:BrushOptions={kind:'Vector',size:12,smooth:30,simplify:10,pressure:true};
/** Filled vector ribbon with bounded averaged normals; not a union of overlapping dabs. */
export function brushDraft(input:Sample[],o:BrushOptions):StrokeDraft|null{
 if(o.kind!=='Vector'||!validOptions(o))return null;
 const p=processSamples(input,o,o.pressure);if(!p.length||p.length*2+14>MAX_ANCHORS)return null;
 const radius=(i:number)=>o.size*.5*(o.pressure?Math.max(.1,p[i].pressure):1);
 const at=(i:number,a:number):Vec2=>({x:p[i].x+radius(i)*Math.cos(a),y:p[i].y+radius(i)*Math.sin(a)});
 const direction=(a:Vec2,b:Vec2)=>Math.atan2(b.y-a.y,b.x-a.x);
 let outline:Vec2[]=[];
 if(p.length===1){outline=Array.from({length:16},(_,j)=>at(0,2*Math.PI*j/16));}
 else{
 const angles=p.map((z,i)=>{const a=direction(p[Math.max(0,i-1)],z),b=direction(z,p[Math.min(p.length-1,i+1)]);if(i===0)return b;if(i===p.length-1)return a;const x=Math.cos(a)+Math.cos(b),y=Math.sin(a)+Math.sin(b);return Math.hypot(x,y)<1e-8?b:Math.atan2(y,x);});
 const left=p.map((_,i)=>at(i,angles[i]+Math.PI/2)),right=p.map((_,i)=>at(i,angles[i]-Math.PI/2));const end=p.length-1;
 outline=[...left,...Array.from({length:7},(_,j)=>at(end,angles[end]+Math.PI/2-Math.PI*(j+1)/8)),...right.reverse(),...Array.from({length:7},(_,j)=>at(0,angles[0]-Math.PI/2-Math.PI*(j+1)/8))];
 }
 return {anchors:pointAnchors(outline),closed:true,appearance:{fill:{Solid:{...(o.color??{r:.16,g:.14,b:.09,a:1})}},stroke:{paint:'None',width:0,cap:'Round',join:'Round'},opacity:1,blend_mode:'Normal',visible:true}};
}
