import type {Color,Vec2} from '../../../../packages/contracts/src/generated.ts';
import {validColor} from './T20-eyedropper.ts';
export const TEXT_FONTS=['Segoe UI','Arial','Serif'] as const;
export type TextOptions={text:string;font:string;size:number;align:'Izquierda'|'Centro'|'Derecha';color:Color};
export type TextDraft=TextOptions & {origin:Vec2;anchor:'start'|'middle'|'end'};
export const MAX_TEXT_LENGTH=1024;
export const defaultTextOptions:TextOptions={text:'',font:'Segoe UI',size:24,align:'Izquierda',color:{r:.16,g:.14,b:.09,a:1}};
/** Transient browser preview only. No command or document serialization. */
export function textDraft(origin:Vec2,o:TextOptions):TextDraft|null{
 if(![origin.x,origin.y].every(x=>Number.isFinite(x)&&Math.abs(x)<=1e9)||typeof o.text!=='string'||!o.text.trim()||o.text.length>MAX_TEXT_LENGTH||/[\u0000-\u001f\u007f]/u.test(o.text)||!(TEXT_FONTS as readonly string[]).includes(o.font)||!Number.isFinite(o.size)||o.size<1||o.size>200||!['Izquierda','Centro','Derecha'].includes(o.align)||!validColor(o.color))return null;
 return {...o,color:{...o.color},origin:{...origin},anchor:o.align==='Centro'?'middle':o.align==='Derecha'?'end':'start'};
}
