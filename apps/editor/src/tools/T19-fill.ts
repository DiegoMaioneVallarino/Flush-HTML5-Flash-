import type {Command,Id,Vec2,Color} from '../../../../packages/contracts/src/generated.ts';
import {validColor} from './T20-eyedropper.ts';
export type FillOptions={mode:'Vector'|'Raster';color:'Amarillo'|'Negro'|'Blanco'|'Azul'|'Rojo'|'Muestreado';gap:number;sampledColor?:Color};
export const defaultFillOptions:FillOptions={mode:'Vector',color:'Amarillo',gap:0};
const palette={Amarillo:{r:1,g:.79,b:.16,a:1},Negro:{r:.12,g:.12,b:.12,a:1},Blanco:{r:1,g:1,b:1,a:1},Azul:{r:.24,g:.55,b:.85,a:1},Rojo:{r:.85,g:.2,b:.2,a:1}};
export function fillCommand(composition:Id,layer:Id,point:Vec2,options:FillOptions):Command|null{
 if(options.mode!=='Vector'||options.gap!==0||!(options.color==='Muestreado'?validColor(options.sampledColor):Object.prototype.hasOwnProperty.call(palette,options.color))||![point.x,point.y].every(x=>Number.isFinite(x)&&x>=0&&x<=32768))return null;
 return {id:'VEC-016',composition,layer,point:{...point},fill:{Solid:{...(options.color==='Muestreado'?options.sampledColor!:palette[options.color])}},gap_tolerance:0};
}
