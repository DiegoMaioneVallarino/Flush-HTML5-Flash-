import type {Command,GeometryRow,Id,Vec2} from '../../../../packages/contracts/src/generated.ts';
/** First knife gesture: a single transverse contact on an authored open stroke. */
export function knifeEligible(row:GeometryRow,layer:Id):boolean {
 return row.layer===layer&&!row.locked&&!row.primitive&&!!row.topology&&row.appearance.fill==='None'&&row.appearance.visible&&row.appearance.opacity>0&&row.appearance.stroke.width>0&&row.appearance.stroke.paint!=='None'&&row.topology.contours.every(c=>!c.closed);
}
export function knifeCommand(composition:Id,entity:Id,start:Vec2,end:Vec2):Command|null {
 if(![start.x,start.y,end.x,end.y].every(v=>Number.isFinite(v)&&Math.abs(v)<=1e9)||Math.hypot(end.x-start.x,end.y-start.y)<1e-6)return null;
 return {id:'VEC-009',composition,entity,start:{...start},end:{...end}};
}
