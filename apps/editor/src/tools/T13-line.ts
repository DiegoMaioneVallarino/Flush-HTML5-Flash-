import type {Vec2,Command,Id,Color} from '../../../../packages/contracts/src/generated.ts';
import type {ViewMock,ViewSize} from '../stores/session.ts';
import {viewScale} from '../stores/session.ts';
import {strokeCommand,type StrokeDraft} from './T10-pencil.ts';
import {validColor} from './T20-eyedropper.ts';
export type LineOptions={width:number;angle:number;useSampled?:boolean;sampledColor?:Color};
export const defaultLineOptions:LineOptions={width:2,angle:0};
const valid=(p:Vec2)=>[p.x,p.y].every(x=>Number.isFinite(x)&&Math.abs(x)<=1e9);
export function validLineOptions(o:LineOptions):boolean{return (!o.useSampled||validColor(o.sampledColor))&&Number.isFinite(o.width)&&o.width>=.1&&o.width<=100&&Number.isFinite(o.angle)&&Math.abs(o.angle)<=180;}
export function snapLinePoint(p:Vec2,v:ViewMock,b:ViewSize,s:ViewSize):Vec2{
 if(!v.snap||!valid(p))return {...p};
 const scale=viewScale(v,b,s);const snap=(axis:'x'|'y')=>{const x=p[axis],c:number[]=[];if(v.snapGrid&&v.grid&&v.spacing>0)c.push(Math.round(x/v.spacing)*v.spacing);if(v.snapGuides&&v.showGuides)c.push(...v.guides.filter(g=>g.axis===axis).map(g=>g.position));let best=x,dist=Infinity;for(const q of c){const d=Math.abs(q-x);if(Number.isFinite(d)&&d<dist&&d*scale<=v.tolerance){best=q;dist=d;}}return best;};return {x:snap('x'),y:snap('y')};
}
/** Shift quantizes direction about the configured base angle; preserves radial length. */
export function lineDraft(a:Vec2,b:Vec2,o:LineOptions,shift=false):StrokeDraft|null{
 if(!valid(a)||!valid(b)||!validLineOptions(o))return null;const dx=b.x-a.x,dy=b.y-a.y,len=Math.hypot(dx,dy);if(len<1e-6)return null;
 const base=o.angle*Math.PI/180,step=Math.PI/4,theta=base+Math.round((Math.atan2(dy,dx)-base)/step)*step;
 const end=shift?{x:a.x+len*Math.cos(theta),y:a.y+len*Math.sin(theta)}:{...b};if(!valid(end))return null;
 const mix=(t:number)=>({x:a.x+(end.x-a.x)*t,y:a.y+(end.y-a.y)*t});
 return {anchors:[{position:{...a},incoming:{...a},outgoing:mix(1/3)},{position:end,incoming:mix(2/3),outgoing:{...end}}],closed:false,appearance:{fill:'None',stroke:{paint:{Solid:{...(o.useSampled?o.sampledColor!:{r:.16,g:.14,b:.09,a:1})}},width:o.width,cap:'Butt',join:'Miter'},opacity:1,blend_mode:'Normal',visible:true}};
}
export function lineCommand(composition:Id,layer:Id,d:StrokeDraft):Command|null{return strokeCommand(composition,layer,d);}
