import type {GeometryRow,Vec2,Id,Command} from '../../../../packages/contracts/src/generated.ts';
import {corners} from './T01-selection.ts';
import {rotationDelta} from './T04-rotate.ts';
import {scaleFactors} from './T05-scale.ts';
import {skewAngles} from './T06-skew.ts';
import {worldPivot} from './T07-pivot.ts';
export type Matrix=[number,number,number,number,number,number];
export type HandleKind='scale'|'rotate'|'skewX'|'skewY'|'pivot';
export type Handle={kind:HandleKind;point:Vec2;pivot:Vec2};
export const isTransformTool=(tool:string)=>['T03','T04','T05','T06','T07'].includes(tool);
export const identity:Matrix=[1,0,0,1,0,0];
export function applyMatrix(m:Matrix,p:Vec2):Vec2{return {x:m[0]*p.x+m[2]*p.y+m[4],y:m[1]*p.x+m[3]*p.y+m[5]};}
export function handles(rows:GeometryRow[],tool:string,k:number):Handle[]{
 if(!rows.length||!isTransformTool(tool)||!Number.isFinite(k)||k<=0)return [];
 const pts=rows.flatMap(corners),xs=pts.map(p=>p.x),ys=pts.map(p=>p.y),l=Math.min(...xs),r=Math.max(...xs),t=Math.min(...ys),b=Math.max(...ys),center={x:(l+r)/2,y:(t+b)/2};
 const pivot=rows.length===1?worldPivot(rows[0]):center;
 const out:Handle[]=[];
 if(tool==='T03'||tool==='T05')for(const [x,y,ax,ay] of [[l,t,r,b],[r,t,l,b],[r,b,l,t],[l,b,r,t]])out.push({kind:'scale',point:{x,y},pivot:{x:ax,y:ay}});
 if(tool==='T03'||tool==='T04')out.push({kind:'rotate',point:{x:center.x,y:t-24/k},pivot});
 if(tool==='T03'||tool==='T06')out.push({kind:'skewX',point:{x:center.x,y:b+12/k},pivot:center},{kind:'skewY',point:{x:r+12/k,y:center.y},pivot:center});
 if(tool==='T07'&&rows.length===1)out.push({kind:'pivot',point:pivot,pivot});
 return out;
}
export type Draft={command:Command;matrix:Matrix;pivot?:Vec2};
export function transformDraft(scene:Id,ids:Id[],handle:Handle,start:Vec2,end:Vec2,shift:boolean):Draft|null {
 if(!ids.length||![start.x,start.y,end.x,end.y,handle.pivot.x,handle.pivot.y].every(Number.isFinite))return null;
 const targets=[...new Set(ids)].map(entity=>({root:scene,entity,instance_path:[]})),pivot=handle.pivot,space='scene' as const;
 let m:Matrix=[...identity],command:Command;
 if(handle.kind==='pivot'){if(targets.length!==1)return null;const p={x:pivot.x+end.x-start.x,y:pivot.y+end.y-start.y};return {command:{id:'TRF-005',targets,pivot:p,space,preserveAppearance:true},matrix:m,pivot:p};}
 if(handle.kind==='rotate'){const angle=rotationDelta(start,end,pivot,shift);if(angle===null)return null;const c=Math.cos(angle),s=Math.sin(angle);m=[c,s,-s,c,0,0];command={id:'TRF-002',targets,angle,pivot,space};}
 else if(handle.kind==='scale'){const factors=scaleFactors(start,end,pivot,shift);if(!factors)return null;m=[factors.x,0,0,factors.y,0,0];command={id:'TRF-003',targets,factors,pivot,space};}
 else {const angles=skewAngles(start,end,pivot,handle.kind==='skewX'?'x':'y');if(!angles)return null;const x=Math.tan(angles.x),y=Math.tan(angles.y);m=[1,y,x,1+x*y,0,0];command={id:'TRF-004',targets,angles,pivot,space};}
 m[4]=pivot.x-m[0]*pivot.x-m[2]*pivot.y;m[5]=pivot.y-m[1]*pivot.x-m[3]*pivot.y;
 return m.every(Number.isFinite)?{command,matrix:m}:null;
}
