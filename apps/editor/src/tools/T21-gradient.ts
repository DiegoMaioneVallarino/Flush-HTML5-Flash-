import type {Command,Color,GradientSpec,GeometryRow,Id,Paint} from '../../../../packages/contracts/src/generated.ts';
import {selectable} from './T01-selection.ts';
import {validGradient,copyGradient,validColor} from './T20-eyedropper.ts';
const palette={Negro:{r:0,g:0,b:0,a:1},Amarillo:{r:1,g:.79,b:.16,a:1},Blanco:{r:1,g:1,b:1,a:1},Azul:{r:.24,g:.55,b:.85,a:1},Rojo:{r:.85,g:.2,b:.2,a:1},Transparente:{r:0,g:0,b:0,a:0}};
export type GradientOptions={kind:'Linear'|'Radial';angle:number;first:keyof typeof palette|'Paleta relleno'|'Paleta trazo';last:keyof typeof palette|'Paleta relleno'|'Paleta trazo';paletteFill?:Color;paletteStroke?:Color;spread:GradientSpec['spread'];radius:number;sampled?:GradientSpec;useSampled?:boolean};
export const defaultGradientOptions:GradientOptions={kind:'Linear',angle:0,first:'Amarillo',last:'Negro',spread:'Pad',radius:50};
export function gradientSpec(o:GradientOptions):GradientSpec|null{
 if(o.useSampled)return o.sampled&&validGradient(o.sampled)?copyGradient(o.sampled):null;
 const resolve=(k:GradientOptions['first'])=>k==='Paleta relleno'?o.paletteFill:k==='Paleta trazo'?o.paletteStroke:Object.prototype.hasOwnProperty.call(palette,k)?palette[k]:undefined;const first=resolve(o.first),last=resolve(o.last);
 if(!['Linear','Radial'].includes(o.kind)||!['Pad','Repeat','Reflect'].includes(o.spread)||!Number.isFinite(o.angle)||Math.abs(o.angle)>180||!Number.isFinite(o.radius)||o.radius<1||o.radius>200||!validColor(first)||!validColor(last))return null;
 const a=o.angle*Math.PI/180,dx=Math.cos(a),dy=Math.sin(a),half=.5/Math.max(Math.abs(dx),Math.abs(dy));
 return {kind:o.kind,start:o.kind==='Radial'?{x:.5,y:.5}:{x:.5-half*dx,y:.5-half*dy},end:o.kind==='Radial'?{x:.5+o.radius/100,y:.5}:{x:.5+half*dx,y:.5+half*dy},colors:[{...first},{...last}],spread:o.spread};
}
export function gradientCommand(root:Id,row:GeometryRow,o:GradientOptions):Command|null{
 if(!selectable(row)||row.width<=0||row.height<=0||row.width_profile?.length||!(row.kind==='rectangle'||row.topology?.contours.every(c=>c.closed)))return null;
 const gradient=gradientSpec(o);if(!gradient)return null;const p=row.appearance.fill;
 if(p!=='None'&&'Gradient' in p&&JSON.stringify(p.Gradient)===JSON.stringify(gradient))return null;
 return {id:'APP-004',target:{root,entity:row.id,instance_path:[]},channel:'fill',gradient};
}
export const cssColor=(c:Color)=>`rgb(${Math.round(c.r*255)},${Math.round(c.g*255)},${Math.round(c.b*255)})`;
export const gradientId=(id:Id)=>`native-fill-${id}`;
export function paintCss(p:Paint,id?:Id):string{return p==='None'?'none':'Gradient' in p?(id?`url(#${gradientId(id)})`:'none'):`rgba(${Math.round(p.Solid.r*255)},${Math.round(p.Solid.g*255)},${Math.round(p.Solid.b*255)},${p.Solid.a})`;}
