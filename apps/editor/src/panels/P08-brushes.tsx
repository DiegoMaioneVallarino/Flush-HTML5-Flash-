import React from 'react';
import {Button} from '../../../../packages/editor-ui/src/Button.tsx';
import {pencilDraft,strokePath,validOptions,type Sample} from '../tools/T10-pencil.ts';
import {brushDraft} from '../tools/T11-brush.ts';
export type BrushPreset={name:string;tool:'T10'|'T11';size:number;smooth:number;simplify:number;pressure:boolean};
export const MAX_CUSTOM_PRESETS=24;
export const MAX_PRESET_JSON=2048;
export function validatePreset(value:unknown):BrushPreset|null{
 if(!value||typeof value!=='object'||Array.isArray(value))return null;
 const p=value as BrushPreset;
 if(typeof p.name!=='string'||!p.name.trim()||p.name.trim().length>48||!['T10','T11'].includes(p.tool)||typeof p.pressure!=='boolean'||(p.tool==='T10'&&p.pressure)||!validOptions(p))return null;
 return {name:p.name.trim(),tool:p.tool,size:p.size,smooth:p.smooth,simplify:p.simplify,pressure:p.pressure};
}
export const builtInPresets=():BrushPreset[]=>[
 {name:'Lápiz fino',tool:'T10',size:2,smooth:20,simplify:8,pressure:false},
 {name:'Lápiz suave',tool:'T10',size:6,smooth:80,simplify:20,pressure:false},
 {name:'Pincel uniforme',tool:'T11',size:12,smooth:30,simplify:10,pressure:false},
 {name:'Pincel con presión',tool:'T11',size:18,smooth:35,simplify:10,pressure:true},
 {name:'Pincel grueso',tool:'T11',size:32,smooth:55,simplify:15,pressure:true}];
export function exportPreset(p:BrushPreset):string|null{const clean=validatePreset(p);return clean?JSON.stringify({format:'loosh-brush-preset',version:1,preset:clean},null,2):null;}
export function importPreset(raw:string):BrushPreset|null{if(typeof raw!=='string'||raw.length>MAX_PRESET_JSON)return null;try{const obj=JSON.parse(raw);if(!obj||obj.format!=='loosh-brush-preset'||obj.version!==1)return null;return validatePreset(obj.preset);}catch{return null;}}
export function addPreset(list:BrushPreset[],value:unknown):BrushPreset[] {const p=validatePreset(value);return !p||list.length>=MAX_CUSTOM_PRESETS?[...list]:[...list,p];}
const previewSamples:Sample[]=Array.from({length:25},(_,i)=>({x:14+i*5.5,y:36+13*Math.sin(i/24*Math.PI*2),pressure:.2+.8*Math.sin(i/24*Math.PI)}));
/** Preview uses the same builders as the drawing tools; scale large widths to fit. */
export function presetPreview(p:BrushPreset){const q=validatePreset(p);if(!q)return null;const o={...q,size:Math.min(26,q.size)};const d=q.tool==='T10'?pencilDraft(previewSamples,o):brushDraft(previewSamples,{...o,kind:'Vector'});return d?{path:strokePath(d),closed:d.closed,width:o.size}:null;}
type Props={onApply:(p:BrushPreset)=>void;readCurrent:(tool:BrushPreset['tool'],name:string)=>BrushPreset|null};
type State={custom:BrushPreset[];name:string;target:BrushPreset['tool'];json:string;notice:string};
export class Brushes extends React.Component<Props,State>{
 state:State={custom:[],name:'',target:'T11',json:'',notice:''};
 save=()=>{const p=this.props.readCurrent(this.state.target,this.state.name);if(!p||this.state.custom.length>=MAX_CUSTOM_PRESETS){this.setState({notice:'Ajustes vectoriales o nombre no válidos, o biblioteca llena.'});return;}this.setState(s=>({custom:addPreset(s.custom,p),notice:'Preset guardado en sesión.'}));};
 import=()=>{const p=importPreset(this.state.json);if(!p||this.state.custom.length>=MAX_CUSTOM_PRESETS){this.setState({notice:'JSON no válido, versión incompatible o biblioteca llena.'});return;}this.setState(s=>({custom:addPreset(s.custom,p),notice:'Preset importado en sesión; no se ha aplicado.'}));};
 render(){const {custom,name,target,json,notice}=this.state;const card=(p:BrushPreset,i:number,own:boolean)=>{const v=presetPreview(p);return <div key={(own?'custom':'builtin')+i} className="p08-card"><button className="p08-preset" type="button" onClick={()=>this.props.onApply({...p})} title={`Aplicar ${p.name}`}><svg viewBox="0 0 160 72" aria-hidden="true">{v&&<path d={v.path} fill={v.closed?'currentColor':'none'} stroke={v.closed?'none':'currentColor'} strokeWidth={v.width} strokeLinecap="round" strokeLinejoin="round"/>}</svg><b>{p.name}</b><small>{p.tool==='T10'?'Lápiz':'Pincel'} · {p.size} px · {p.pressure?'Presión':'Uniforme'}</small></button><div className="p08-actions"><Button onClick={()=>this.setState({json:exportPreset(p)??'',notice:'JSON preparado para copiar.'})}>Exportar</Button>{own&&<Button onClick={()=>this.setState(s=>({custom:s.custom.filter((_,j)=>j!==i),notice:'Preset eliminado.'}))}>Eliminar</Button>}</div></div>};
 return <div className="inspector-v3 loosh-p08"><div className="property-group-title">Pinceles <span>Vector · P08</span></div><small>Presets de tamaño, presión, suavizado y simplificación. Color desde P07; vista previa con tamaño limitado.</small><div className="p08-list">{builtInPresets().map((p,i)=>card(p,i,false))}</div><div className="property-group-title">Personalizados <span>{custom.length}/{MAX_CUSTOM_PRESETS}</span></div><div className="p08-list">{custom.map((p,i)=>card(p,i,true))}</div><label>Herramienta <select value={target} onChange={e=>this.setState({target:e.target.value==='T10'?'T10':'T11'})}><option value="T10">Lápiz</option><option value="T11">Pincel</option></select></label><label>Nombre <input value={name} maxLength={48} onChange={e=>this.setState({name:e.target.value})}/></label><Button disabled={!name.trim()||custom.length>=MAX_CUSTOM_PRESETS} onClick={this.save}>Guardar opciones de P02</Button><div className="property-group-title">Importar / exportar <span>JSON v1</span></div><textarea aria-label="JSON de preset" rows={5} maxLength={MAX_PRESET_JSON} value={json} onChange={e=>this.setState({json:e.target.value})}/><Button disabled={!json.trim()||custom.length>=MAX_CUSTOM_PRESETS} onClick={this.import}>Importar preset</Button><small role="status">{notice}</small><small>Sesión actual; copia el JSON para conservarlo. Raster, dureza, spacing, textura y jitter pendientes.</small></div>;
 }
}
