import type {Color,GeometryRow,GradientSpec,Id,Paint,Stroke,Vec2} from '../../../../packages/contracts/src/generated.ts';
import {fillContains,localPoint} from './T01-selection.ts';
export type SampleMode='Color'|'Apariencia';
export type PickedPaint={entity:Id;channel:'fill'|'stroke';color:Color;stroke?:Stroke;gradient?:GradientSpec};
export const validColor=(c:Color|undefined):c is Color=>!!c&&[c.r,c.g,c.b,c.a].every(x=>Number.isFinite(x)&&x>=0&&x<=1);
export function validGradient(g:GradientSpec):boolean{return ['Linear','Radial'].includes(g.kind)&&['Pad','Repeat','Reflect'].includes(g.spread)&&[g.start.x,g.start.y,g.end.x,g.end.y].every(x=>Number.isFinite(x)&&x>=-4&&x<=5)&&Math.hypot(g.end.x-g.start.x,g.end.y-g.start.y)>=1e-6&&g.colors.length===2&&g.colors.every(validColor);}
export function copyGradient(g:GradientSpec):GradientSpec{return {...g,start:{...g.start},end:{...g.end},colors:[{...g.colors[0]},{...g.colors[1]}]};}
/** Object-bounding-box RGBA property sample, not a composited pixel. */
export function samplePaint(p:Paint,row:GeometryRow,local:Vec2):Color|null{
 if(p==='None')return null;if('Solid' in p)return validColor(p.Solid)?{...p.Solid}:null;
 const g=p.Gradient;if(!validGradient(g)||!(row.width>0&&row.height>0))return null;
 const o=row.bounds_origin??{x:0,y:0},x=(local.x-o.x)/row.width-g.start.x,y=(local.y-o.y)/row.height-g.start.y,dx=g.end.x-g.start.x,dy=g.end.y-g.start.y;
 let t=g.kind==='Linear'?(x*dx+y*dy)/(dx*dx+dy*dy):Math.hypot(x,y)/Math.hypot(dx,dy);if(!Number.isFinite(t))return null;
 t=g.spread==='Pad'?Math.max(0,Math.min(1,t)):g.spread==='Repeat'?((t%1)+1)%1:1-Math.abs(((t%2)+2)%2-1);
 const [a,b]=g.colors;return {r:a.r+(b.r-a.r)*t,g:a.g+(b.g-a.g)*t,b:a.b+(b.b-a.b)*t,a:a.a+(b.a-a.a)*t};
}
type Hit=(row:GeometryRow,local:Vec2)=>boolean;
/** Painter order, stroke above fill. Locked visible sources are readable. */
export function pickPaint(rows:GeometryRow[],point:Vec2,mode:SampleMode,strokeHit?:Hit,fillHit?:Hit):PickedPaint|null{
 if(!['Color','Apariencia'].includes(mode))return null;
 for(let i=rows.length-1;i>=0;i--){const r=rows[i],a=r.appearance;if(!a.visible||!(a.opacity>0))continue;const q=localPoint(r,point);if(!q||![q.x,q.y].every(Number.isFinite))continue;
 const hits:[('fill'|'stroke'),Paint,boolean][] = r.width_outline?[['stroke',a.stroke.paint,!!fillHit?.(r,q)]]:[['stroke',a.stroke.paint,a.stroke.width>0&&!!strokeHit?.(r,q)],['fill',a.fill,r.kind==='path'?!!fillHit?.(r,q):fillContains(r,point)]];
 for(const [channel,paint,hit] of hits){if(!hit)continue;const color=samplePaint(paint,r,q);if(!color||color.a<=0)continue;
 const out:PickedPaint={entity:r.id,channel,color};if(mode==='Apariencia'&&paint!=='None'){
 if(channel==='stroke'&&!r.width_profile?.length&&'Solid' in paint)out.stroke={...a.stroke,paint:{Solid:{...paint.Solid}}};
 if(channel==='fill'&&'Gradient' in paint)out.gradient=copyGradient(paint.Gradient);
 }return out;}
 }return null;
}
export const colorLabel=(c:Color)=>'#'+[c.r,c.g,c.b,c.a].map(v=>Math.round(v*255).toString(16).padStart(2,'0')).join('').toUpperCase();
