import type {Vec2} from '../../../../packages/contracts/src/generated.ts';
export function scaleFactors(start:Vec2,end:Vec2,pivot:Vec2,uniform:boolean):Vec2|null {
 const a={x:start.x-pivot.x,y:start.y-pivot.y},b={x:end.x-pivot.x,y:end.y-pivot.y};
 let x=Math.abs(a.x)<1e-6?1:b.x/a.x,y=Math.abs(a.y)<1e-6?1:b.y/a.y;
 if(uniform){const norm=a.x*a.x+a.y*a.y;if(norm<1e-12)return null;x=y=(a.x*b.x+a.y*b.y)/norm;}
 const limit=(n:number)=>Math.sign(n||1)*Math.min(100,Math.max(.01,Math.abs(n)));
 return Number.isFinite(x)&&Number.isFinite(y)?{x:limit(x),y:limit(y)}:null;
}
