import type {Vec2} from '../../../../packages/contracts/src/generated.ts';
export function skewAngles(start:Vec2,end:Vec2,pivot:Vec2,axis:'x'|'y'):Vec2|null {
 const span=axis==='x'?start.y-pivot.y:start.x-pivot.x;if(Math.abs(span)<1e-6)return null;
 const angle=Math.atan((axis==='x'?end.x-start.x:end.y-start.y)/span);
 return Number.isFinite(angle)?(axis==='x'?{x:angle,y:0}:{x:0,y:angle}):null;
}
