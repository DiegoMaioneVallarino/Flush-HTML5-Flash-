import type {Color,Vec2} from '../../../../packages/contracts/src/generated.ts';
import {rectangleDraft} from './T14-rectangle.ts';
import type {Color,ShapeDraft} from './T15-ellipse.ts';
export type PolygonOptions={sides:number;star:boolean;innerRatio:number;radius:number;fill:boolean;stroke:boolean;fillColor?:Color;strokeColor?:Color};
export const defaultPolygonOptions:PolygonOptions={sides:5,star:false,innerRatio:0.5,radius:0,fill:true,stroke:true};
export function polygonDraft(a:Vec2,b:Vec2,o:PolygonOptions,shift=false):ShapeDraft|null{
 if(!Number.isInteger(o.sides)||o.sides<3||o.sides>64||!Number.isFinite(o.radius)||o.radius<0||o.radius>1e9||!Number.isFinite(o.innerRatio)||o.innerRatio<.05||o.innerRatio>1)return null;
 const d=rectangleDraft(a,b,{radius:0,ratio:false,fill:o.fill,stroke:o.stroke,fillColor:o.fillColor,strokeColor:o.strokeColor},shift);return d?{...d,shape:{kind:'polygon',sides:o.sides,inner_ratio:o.star?o.innerRatio:1,corner_radius:o.radius}}:null;
}
