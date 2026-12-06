import type {Command,GeometryRow,Id,Vec2,WidthSample} from '../../../../packages/contracts/src/generated.ts';
import {localPoint,selectable} from './T01-selection.ts';
export type WidthOptions={mode:'edit'|'reset';width:number};
export const defaultWidthOptions:WidthOptions={mode:'edit',width:12};
export function lineEndpoints(r:GeometryRow):[Vec2,Vec2]|null{
 const c=r.topology?.contours[0],s=c?.segments[0];if(!selectable(r)||r.primitive||r.topology?.contours.length!==1||!c||c.closed||c.vertices.length!==2||c.segments.length!==1||!s||r.appearance.fill!=='None'||r.appearance.stroke.paint==='None'||r.appearance.stroke.cap!=='Butt'||r.appearance.stroke.width<=0)return null;
 const a=c.vertices[0].position,b=c.vertices[1].position,dx=b.x-a.x,dy=b.y-a.y,len=Math.hypot(dx,dy);if(!Number.isFinite(len)||len<1e-6)return null;
 let last=0;for(const q of [s.control1,s.control2]){const x=q.x-a.x,y=q.y-a.y,d=(x*dx+y*dy)/len;if(Math.abs((x*dy-y*dx)/len)>1e-7*Math.max(len,1)||d<last-1e-7*len||d>len+1e-7*len)return null;last=d;}return [a,b];
}
export function updateWidth(profile:WidthSample[],base:number,t:number,width:number):WidthSample[]|null{
 if(![base,t,width].every(Number.isFinite)||base<.1||base>500||width<.1||width>500||t<0||t>1)return null;
 const p=profile.length?profile.map(s=>({...s})):[{t:0,width:base},{t:1,width:base}];
 if(p.length<2||p.length>64||p[0].t!==0||p[p.length-1].t!==1||p.some((s,i)=>!Number.isFinite(s.t)||!Number.isFinite(s.width)||s.width<.1||s.width>500||(i>0&&s.t-p[i-1].t<1e-6)))return null;
 const near=p.reduce((k,s,i)=>Math.abs(s.t-t)<Math.abs(p[k].t-t)?i:k,0);
 if(Math.abs(p[near].t-t)<.015){if(p[near].width===width)return null;p[near].width=width;}else{if(p.length>=64)return null;p.push({t,width});p.sort((a,b)=>a.t-b.t);}return p;
}
export function widthCommand(root:Id,r:GeometryRow,point:Vec2,o:WidthOptions,tolerance:number):Command|null{
 const ab=lineEndpoints(r);if(!ab||!Number.isFinite(tolerance)||tolerance<0||!['edit','reset'].includes(o.mode))return null;
 const q=localPoint(r,point);if(!q)return null;const [a,b]=ab,dx=b.x-a.x,dy=b.y-a.y;const t=Math.max(0,Math.min(1,((q.x-a.x)*dx+(q.y-a.y)*dy)/(dx*dx+dy*dy)));
 const [m,n,p,k,x,y]=r.matrix;const local={x:a.x+dx*t,y:a.y+dy*t};if(Math.hypot(point.x-(m*local.x+p*local.y+x),point.y-(n*local.x+k*local.y+y))>tolerance)return null;
 const profile=o.mode==='reset'?(r.width_profile?.length?[]:null):updateWidth(r.width_profile??[],r.appearance.stroke.width,t,o.width);if(!profile)return null;
 return {id:'APP-003',target:{root,entity:r.id,instance_path:[]},profile};
}
