import type {Color,ShapeKind,Vec2,Command,Id} from '../../../../packages/contracts/src/generated.ts';
import {rectangleDraft,type RectangleDraft} from './T14-rectangle.ts';
export type EllipseOptions={mode:'Elipse'|'Círculo'|'Arco';start:number;sweep:number;fill:boolean;stroke:boolean;fillColor?:Color;strokeColor?:Color};
export const defaultEllipseOptions:EllipseOptions={mode:'Elipse',start:0,sweep:90,fill:true,stroke:true};
export type ShapeDraft=RectangleDraft & {shape:ShapeKind};
export function ellipseDraft(a:Vec2,b:Vec2,o:EllipseOptions,shift=false):ShapeDraft|null{
 const arc=o.mode==='Arco';if(arc&&(!Number.isFinite(o.start)||Math.abs(o.start)>360||!Number.isFinite(o.sweep)||Math.abs(o.sweep)<.01||Math.abs(o.sweep)>=360))return null;
 const d=rectangleDraft(a,b,{radius:0,ratio:o.mode==='Círculo',fill:!arc&&o.fill,stroke:o.stroke,fillColor:o.fillColor,strokeColor:o.strokeColor},shift);return d?{...d,shape:arc?{kind:'arc',start:o.start,sweep:o.sweep}:{kind:'ellipse'}}:null;
}
export function shapeCommand(composition:Id,layer:Id,d:ShapeDraft):Command{return {id:'VEC-003',composition,layer,origin:d.origin,width:d.width,height:d.height,radii:[0,0,0,0],shape:d.shape,appearance:d.appearance};}
const mix=(a:Vec2,b:Vec2,t:number)=>({x:a.x+(b.x-a.x)*t,y:a.y+(b.y-a.y)*t});
const xy=(p:Vec2)=>`${p.x} ${p.y}`;
/** Same cubic construction as Rust; only for ephemeral preview. */
export function shapePath(d:ShapeDraft):string{
 const s=d.shape,rx=d.width/2,ry=d.height/2,at=(a:number,r=1)=>({x:rx+rx*r*Math.cos(a),y:ry+ry*r*Math.sin(a)});let curves:Vec2[][]=[];
 if(s.kind==='polygon'){
  const n=s.sides*(s.inner_ratio<1?2:1),v=Array.from({length:n},(_,i)=>at(-Math.PI/2+2*Math.PI*i/n,s.inner_ratio<1&&i%2===1?s.inner_ratio:1));const line=(a:Vec2,b:Vec2)=>[a,mix(a,b,1/3),mix(a,b,2/3),b];
  if(s.corner_radius===0)curves=v.map((a,i)=>line(a,v[(i+1)%n]));else{const cut=(a:Vec2,b:Vec2)=>mix(a,b,Math.min(.49,s.corner_radius/Math.hypot(a.x-b.x,a.y-b.y)));const ins=v.map((a,i)=>cut(a,v[(i+n-1)%n])),outs=v.map((a,i)=>cut(a,v[(i+1)%n]));curves=v.flatMap((a,i)=>[[ins[i],mix(ins[i],a,2/3),mix(outs[i],a,2/3),outs[i]],line(outs[i],ins[(i+1)%n])]);}
 }else{const start=s.kind==='arc'?s.start:0,sweep=s.kind==='arc'?s.sweep:360,n=Math.ceil(Math.abs(sweep)/90),step=sweep*Math.PI/180/n,k=4/3*Math.tan(step/4);for(let i=0;i<n;i++){const a=start*Math.PI/180+i*step,b=a+step,p=curves.length?curves[curves.length-1][3]:at(a),q=s.kind==='ellipse'&&i===n-1?curves[0][0]:at(b);curves.push([p,{x:p.x-k*rx*Math.sin(a),y:p.y+k*ry*Math.cos(a)},{x:q.x+k*rx*Math.sin(b),y:q.y-k*ry*Math.cos(b)},q]);}}
 return curves.length?'M '+xy(curves[0][0])+curves.map(c=>' C '+c.slice(1).map(xy).join(' ')).join('')+(s.kind==='arc'?'':' Z'):'';
}
