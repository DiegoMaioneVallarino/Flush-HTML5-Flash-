import type {Command,GeometryRow,Id,Stroke,Color} from '../../../../packages/contracts/src/generated.ts';
import {selectable} from './T01-selection.ts';
import {validColor} from './T20-eyedropper.ts';
export type StrokeOptions={color:'Negro'|'Amarillo'|'Blanco'|'Azul'|'Rojo'|'Muestreado';sampledColor?:Color;sampledStroke?:Stroke;width:number;cap:'Butt'|'Round'|'Square';join:'Miter'|'Round'|'Bevel'};
export const defaultStrokeOptions:StrokeOptions={color:'Negro',width:2,cap:'Round',join:'Round'};
const palette={Negro:{r:.12,g:.12,b:.12,a:1},Amarillo:{r:1,g:.79,b:.16,a:1},Blanco:{r:1,g:1,b:1,a:1},Azul:{r:.24,g:.55,b:.85,a:1},Rojo:{r:.85,g:.2,b:.2,a:1}};
export function strokeSpec(o:StrokeOptions):Stroke|null{
 if(!(o.color==='Muestreado'?validColor(o.sampledColor):Object.prototype.hasOwnProperty.call(palette,o.color))||!Number.isFinite(o.width)||o.width<.1||o.width>100||!['Butt','Round','Square'].includes(o.cap)||!['Miter','Round','Bevel'].includes(o.join))return null;
 const s=o.color==='Muestreado'?o.sampledStroke:undefined;
 if(s){if(s.paint==='None'||!('Solid' in s.paint)||!validColor(s.paint.Solid)||!Number.isFinite(s.width)||s.width<.1||s.width>100||!['Butt','Round','Square'].includes(s.cap)||!['Miter','Round','Bevel'].includes(s.join))return null;return {...s,paint:{Solid:{...s.paint.Solid}}};}
 return {paint:{Solid:{...(o.color==='Muestreado'?o.sampledColor!:palette[o.color])}},width:o.width,cap:o.cap,join:o.join};
}
export function appearanceStrokeCommand(root:Id,row:GeometryRow,o:StrokeOptions):Command|null{
 if(!selectable(row))return null;const stroke=strokeSpec(o);if(!stroke)return null;
 const old=row.appearance.stroke;if(old.paint!=='None'&&'Solid' in old.paint&&stroke.paint!=='None'&&'Solid' in stroke.paint&&old.width===stroke.width&&old.cap===stroke.cap&&old.join===stroke.join&&(['r','g','b','a'] as const).every(k=>old.paint!=='None'&&'Solid' in old.paint&&stroke.paint!=='None'&&'Solid' in stroke.paint&&old.paint.Solid[k]===stroke.paint.Solid[k]))return null;
 return {id:'APP-002',targets:[{root,entity:row.id,instance_path:[]}],stroke};
}
