import type {GeometryRow,Id,Vec2,Command} from '../../../../packages/contracts/src/generated.ts';
export type Box={x:number;y:number;width:number;height:number};
export const boxBetween=(a:Vec2,b:Vec2):Box=>({x:Math.min(a.x,b.x),y:Math.min(a.y,b.y),width:Math.abs(a.x-b.x),height:Math.abs(a.y-b.y)});
export function corners(r:GeometryRow):Vec2[]{const [a,b,c,d,e,f]=r.matrix;const {width:w,height:h}=r;return [[0,0],[w,0],[w,h],[0,h]].map(([x,y])=>({x:a*x+c*y+e,y:b*x+d*y+f}));}
export function bounds(r:GeometryRow):Box{const p=corners(r),xs=p.map(v=>v.x),ys=p.map(v=>v.y);return boxBetween({x:Math.min(...xs),y:Math.min(...ys)},{x:Math.max(...xs),y:Math.max(...ys)});}
export function localPoint(r:GeometryRow,p:Vec2):Vec2|null{const [a,b,c,d,e,f]=r.matrix,det=a*d-b*c;if(!Number.isFinite(det)||Math.abs(det)<1e-12)return null;const x=p.x-e,y=p.y-f;return {x:(d*x-c*y)/det,y:(a*y-b*x)/det};}
const alpha=(p:GeometryRow['appearance']['fill'])=>p==='None'?0:p.Solid.a;
export const selectable=(r:GeometryRow)=>!r.locked&&r.appearance.visible&&r.appearance.opacity>0&&(alpha(r.appearance.fill)>0||(alpha(r.appearance.stroke.paint)>0&&r.appearance.stroke.width>0));
/** Fill containment of normalized corner arcs. Stroke containment uses the SVG path engine in the viewport. */
export function fillContains(r:GeometryRow,p:Vec2):boolean{const q=localPoint(r,p);if(!q||alpha(r.appearance.fill)<=0)return false;const {x,y}=q,w=r.width,h=r.height,[a,b,c,d]=r.radii;if(x<0||y<0||x>w||y>h)return false;for(const [cx,cy,rad,active] of [[a,a,a,x<a&&y<a],[w-b,b,b,x>w-b&&y<b],[w-c,h-c,c,x>w-c&&y>h-c],[d,h-d,d,x<d&&y>h-d]] as [number,number,number,boolean][]){if(active&&Math.hypot(x-cx,y-cy)>rad)return false;}return true;}
export function hitTest(rows:GeometryRow[],p:Vec2,strokeHit?:(r:GeometryRow,local:Vec2)=>boolean):Id|null{for(let i=rows.length-1;i>=0;i--){const r=rows[i];if(!selectable(r))continue;const q=localPoint(r,p);if(q&&(fillContains(r,p)||(alpha(r.appearance.stroke.paint)>0&&r.appearance.stroke.width>0&&strokeHit?.(r,q))))return r.id;}return null;}
/** Area mode uses transformed geometric AABB intersection, not pixel coverage. */
export function marquee(rows:GeometryRow[],b:Box):Id[]{return rows.filter(r=>{if(!selectable(r))return false;const x=bounds(r);return x.x<=b.x+b.width&&x.x+x.width>=b.x&&x.y<=b.y+b.height&&x.y+x.height>=b.y;}).map(r=>r.id);}
export function selectionChange(previous:Id[],ids:Id[],mode:'replace'|'toggle'|'add'):Id[]{if(mode==='replace')return [...new Set(ids)];const out=new Set(previous);for(const id of ids){if(mode==='toggle'&&out.has(id))out.delete(id);else out.add(id);}return [...out];}
export function pruneSelection(rows:GeometryRow[],ids:Id[]):Id[]{const valid=new Set(rows.filter(selectable).map(r=>r.id));return [...new Set(ids)].filter(id=>valid.has(id));}
export function moveCommand(composition:Id,ids:Id[],delta:Vec2):Command|null{if(!ids.length||!Number.isFinite(delta.x)||!Number.isFinite(delta.y)||(!delta.x&&!delta.y))return null;return {id:'TRF-001',targets:[...new Set(ids)].map(entity=>({root:composition,entity,instance_path:[]})),delta,space:'scene'};}
