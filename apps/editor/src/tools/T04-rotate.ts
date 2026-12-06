import type {Vec2} from '../../../../packages/contracts/src/generated.ts';
export function rotationDelta(start:Vec2,end:Vec2,pivot:Vec2,snap:boolean):number|null {
 const a={x:start.x-pivot.x,y:start.y-pivot.y},b={x:end.x-pivot.x,y:end.y-pivot.y};
 if(Math.hypot(a.x,a.y)<1e-6||Math.hypot(b.x,b.y)<1e-6)return null;
 const angle=Math.atan2(a.x*b.y-a.y*b.x,a.x*b.x+a.y*b.y);
 return Number.isFinite(angle)?(snap?Math.round(angle/(Math.PI/12))*Math.PI/12:angle):null;
}
