import React from 'react';
import type {Color} from '../../../../packages/contracts/src/generated.ts';
import {Button} from '../../../../packages/editor-ui/src/Button.tsx';
import {validColor,colorLabel} from '../tools/T20-eyedropper.ts';
export type Channel='fill'|'stroke';
export type Swatch={id:number;name:string;color:Color};
export type PaletteState={fill:Color;stroke:Color;swatches:Swatch[];nextId:number};
export const MAX_SWATCHES=24;
export const initialPalette=():PaletteState=>({fill:{r:1,g:.79,b:.16,a:1},stroke:{r:.16,g:.14,b:.09,a:1},swatches:[],nextId:1});
export const setPaletteColor=(p:PaletteState,channel:Channel,c:Color):PaletteState=>validColor(c)?{...p,[channel]:{...c}}:p;
export function parseHex(raw:string,alpha=1):Color|null{const s=raw.trim().replace(/^#/,'');if(!/^(?:[\da-f]{6}|[\da-f]{8})$/i.test(s)||!Number.isFinite(alpha)||alpha<0||alpha>1)return null;const byte=(i:number)=>parseInt(s.slice(i,i+2),16)/255;return {r:byte(0),g:byte(2),b:byte(4),a:s.length===8?byte(6):alpha};}
export function rgbToHsv(c:Color){const {r,g,b}=c,v=Math.max(r,g,b),d=v-Math.min(r,g,b);let h=0;if(d)h=60*(v===r?(g-b)/d:v===g?2+(b-r)/d:4+(r-g)/d);return {h:(h+360)%360,s:v?d/v:0,v};}
export function hsvToRgb(h:number,s:number,v:number,a:number):Color|null{if(![h,s,v,a].every(Number.isFinite)||h<0||h>360||s<0||s>1||v<0||v>1||a<0||a>1)return null;const k=(n:number)=>(n+h/60)%6,f=(n:number)=>v-v*s*Math.max(0,Math.min(k(n),4-k(n),1));return {r:f(5),g:f(3),b:f(1),a};}
const cleanName=(s:string)=>s.trim().slice(0,48);
export function addSwatch(p:PaletteState,c:Color,name:string):PaletteState{const n=cleanName(name);if(!n||!validColor(c)||p.swatches.length>=MAX_SWATCHES||!Number.isSafeInteger(p.nextId)||p.nextId>=Number.MAX_SAFE_INTEGER)return p;return {...p,nextId:p.nextId+1,swatches:[...p.swatches,{id:p.nextId,name:n,color:{...c}}]};}
export function renameSwatch(p:PaletteState,id:number,name:string):PaletteState{const n=cleanName(name);return !n||!p.swatches.some(s=>s.id===id)?p:{...p,swatches:p.swatches.map(s=>s.id===id?{...s,name:n}:s)};}
export const removeSwatch=(p:PaletteState,id:number):PaletteState=>({...p,swatches:p.swatches.filter(s=>s.id!==id)});
const css=(c:Color)=>`rgba(${Math.round(c.r*255)},${Math.round(c.g*255)},${Math.round(c.b*255)},${c.a})`;
type Props={palette:PaletteState;onColor:(channel:Channel,c:Color)=>void;onSwatches:(update:(p:PaletteState)=>PaletteState)=>void};
export class ColorSwatches extends React.Component<Props,{channel:Channel;mode:'RGB'|'HSV';selected:number|null;name:string}>{
 state={channel:'fill' as Channel,mode:'RGB' as 'RGB'|'HSV',selected:null as number|null,name:''};
 render(){const {palette:p,onColor,onSwatches}=this.props,{channel,mode,selected,name}=this.state,c=p[channel],hsv=rgbToHsv(c),sel=p.swatches.find(s=>s.id===selected);const change=(color:Color|null)=>{if(color)onColor(channel,color)};
 const fields=mode==='RGB'?[['R',c.r*255,255],['G',c.g*255,255],['B',c.b*255,255]]:[['H',hsv.h,360],['S',hsv.s*100,100],['V',hsv.v*100,100]];
 return <div className="inspector-v3 loosh-p07"><div className="property-group-title">Color activo <span>sRGB · RGBA</span></div><div className="property-pair">{(['fill','stroke'] as Channel[]).map(ch=><button type="button" key={ch} className={'p07-channel '+(channel===ch?'p07-active':'')} aria-pressed={channel===ch} onClick={()=>this.setState({channel:ch})}><span style={{background:css(p[ch])}}/>{ch==='fill'?'Relleno':'Trazo'}</button>)}</div>
 <div className="appearance-row"><label>Color <input aria-label="Elegir color RGB" type="color" value={colorLabel(c).slice(0,7)} onChange={e=>change(parseHex(e.target.value,c.a))}/></label><label>Hex <input key={colorLabel(c)} aria-label="Hex RGBA" defaultValue={colorLabel(c)} maxLength={9} onBlur={e=>{const q=parseHex(e.target.value,c.a);if(q)change(q);else e.target.value=colorLabel(c)}} onKeyDown={e=>{if(e.key==='Enter')e.currentTarget.blur();if(e.key==='Escape'){e.currentTarget.value=colorLabel(c);e.currentTarget.blur()}}}/></label></div>
 <div className="property-pair">{(['RGB','HSV'] as const).map(m=><Button key={m} active={mode===m} onClick={()=>this.setState({mode:m})}>{m}</Button>)}</div>
 {fields.map(([label,value,max],i)=><label key={mode+label} className="p07-range"><span>{label}</span><input type="range" min={0} max={Number(max)} step={1} value={Math.round(Number(value))} onChange={e=>{const n=Number(e.target.value);if(mode==='RGB')change({...c,[['r','g','b'][i]]:n/255});else change(hsvToRgb(i===0?n:hsv.h,i===1?n/100:hsv.s,i===2?n/100:hsv.v,c.a))}}/><output>{Math.round(Number(value))}</output></label>)}
 <label className="p07-range"><span>α</span><input aria-label="Opacidad" type="range" min={0} max={100} value={Math.round(c.a*100)} onChange={e=>change({...c,a:Number(e.target.value)/100})}/><output>{Math.round(c.a*100)}%</output></label>
 <div className="property-group-title">Muestras <span>{p.swatches.length}/{MAX_SWATCHES} · sesión</span></div><div className="p07-swatches">{p.swatches.map(s=><button key={s.id} type="button" aria-label={s.name} title={`${s.name} · ${colorLabel(s.color)}`} aria-pressed={s.id===selected} className={s.id===selected?'p07-active':''} style={{background:css(s.color)}} onClick={()=>{onColor(channel,s.color);this.setState({selected:s.id,name:s.name})}}/>)}</div>
 <div className="appearance-row"><input aria-label="Nombre de muestra" value={name} maxLength={48} placeholder="Nombre" onChange={e=>this.setState({name:e.target.value})}/><Button disabled={!name.trim()||p.swatches.length>=MAX_SWATCHES} onClick={()=>{onSwatches(q=>addSwatch(q,c,name));this.setState({selected:null,name:''})}}>Añadir</Button></div><div className="property-pair"><Button disabled={!sel||!name.trim()} onClick={()=>sel&&onSwatches(q=>renameSwatch(q,sel.id,name))}>Renombrar</Button><Button disabled={!sel} onClick={()=>{if(sel)onSwatches(q=>removeSwatch(q,sel.id));this.setState({selected:null,name:''})}}>Eliminar</Button></div><p className="sample-note">Colores para las próximas operaciones. Las muestras no están vinculadas a figuras existentes. Gradientes: extremos en T21.</p></div>;
 }
}
