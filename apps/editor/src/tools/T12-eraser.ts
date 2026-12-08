import type {Command,GeometryRow,Id,Vec2} from '../../../../packages/contracts/src/generated.ts';
import {knifeEligible} from './T18-knife.ts';
export type EraserOptions={size:number;mode:'Vector'|'Raster';hardness:number};
export const defaultEraserOptions:EraserOptions={size:12,mode:'Vector',hardness:100};
export function eraserEligible(row:GeometryRow,layer:Id):boolean {
 return knifeEligible(row,layer)&&row.appearance.stroke.paint!=='None'&&'Solid' in row.appearance.stroke.paint&&row.appearance.stroke.paint.Solid.a>0;
}
export function eraserRadius(options:EraserOptions):number|null {
 return options.mode==='Vector'&&options.hardness===100&&Number.isFinite(options.size)&&options.size>=1&&options.size<=500?options.size/2:null;
}
export function eraserCommand(composition:Id,entity:Id,center:Vec2,radius:number):Command|null {
 if(![center.x,center.y].every(v=>Number.isFinite(v)&&Math.abs(v)<=1e9)||!Number.isFinite(radius)||radius<.5||radius>250)return null;
 return {id:'VEC-015',composition,entity,center:{...center},radius};
}
