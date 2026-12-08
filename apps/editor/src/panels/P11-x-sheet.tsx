import React from 'react';
import {Button} from '../../../../packages/editor-ui/src/Button.tsx';

// Offline presentation fixture only. No wire IDs, document edits or Rust dispatch.
// UI frames are one-based; intervals are zero-based and half-open, as in exposure.rs.
export type SheetExposure={id:number;start:number;end:number;drawing:string|null};
export type SheetTrack={id:string;name:string;drawings:readonly string[];intervals:readonly SheetExposure[]};
export type SheetModel={duration:number;tracks:readonly SheetTrack[]};
export type SheetRange={start:number;end:number};
export type SheetClip={track:string;length:number;intervals:readonly Omit<SheetExposure,'id'>[]};
export type SheetEdit=
 | {type:'insert';track:string;range:SheetRange;drawing:string|null}
 | {type:'resize';track:string;frame:number;end:number}
 | {type:'split';track:string;frame:number}
 | {type:'blank';track:string;frame:number}
 | {type:'delete';track:string;frame:number}
 | {type:'substitute';track:string;frame:number;drawing:string}
 | {type:'paste';track:string;frame:number;clip:SheetClip};
export type SheetHistory={states:readonly SheetModel[];cursor:number;nextId:number};
export const PAGE_SIZE=24;
const validInt=(n:number)=>Number.isSafeInteger(n);
const validRange=(m:SheetModel,r:SheetRange)=>validInt(r.start)&&validInt(r.end)&&r.start>=0&&r.start<r.end&&r.end<=m.duration;
export const selectedRange=(anchor:number,frame:number):SheetRange=>({start:Math.min(anchor,frame)-1,end:Math.max(anchor,frame)});
export function makeSheet(duration:number):SheetHistory{
 if(!validInt(duration)||duration<1||duration>100000)throw new Error('Duración de muestra inválida');
 let id=1;
 const make=(key:string,name:string,drawings:string[],ranges:[number,number,string|null][]):SheetTrack=>({id:key,name,drawings,intervals:ranges.filter(r=>r[0]<duration).map(r=>({id:id++,start:r[0],end:Math.min(r[1],duration),drawing:r[2]}))});
 const tracks=[make('head','Cabeza',['H1','H2'],[[0,6,'H1'],[6,12,'H2'],[12,18,'H1']]),make('eyes','Ojos',['E1','E2','E3'],[[0,4,'E1'],[4,6,'E2'],[6,10,'E1'],[10,12,null],[14,18,'E3']]),make('mouth','Boca',['M1','M2','M3'],[[0,3,'M1'],[3,7,'M2'],[7,10,'M3'],[10,14,'M1']])];
 return {states:[{duration,tracks}],cursor:0,nextId:id};
}
export const currentSheet=(h:SheetHistory)=>h.states[h.cursor];
export function exposureAt(track:SheetTrack,frame:number):SheetExposure|undefined{
 let lo=0,hi=track.intervals.length;
 while(lo<hi){const mid=(lo+hi)>>>1;if(track.intervals[mid].start<=frame)lo=mid+1;else hi=mid;}
 const found=track.intervals[lo-1];return found&&frame<found.end?found:undefined;
}
export function copySheetRange(m:SheetModel,trackId:string,range:SheetRange):SheetClip|null{
 const t=m.tracks.find(t=>t.id===trackId);if(!t||!validRange(m,range))return null;
 return {track:trackId,length:range.end-range.start,intervals:t.intervals.filter(e=>e.start<range.end&&e.end>range.start).map(e=>({start:Math.max(e.start,range.start)-range.start,end:Math.min(e.end,range.end)-range.start,drawing:e.drawing}))};
}
export function moveSheetHistory(h:SheetHistory,delta:-1|1):SheetHistory{
 const cursor=h.cursor+delta;return cursor<0||cursor>=h.states.length?h:{...h,cursor};
}
export function editSheet(h:SheetHistory,a:SheetEdit):{history:SheetHistory;message:string}{
 const m=currentSheet(h),t=m.tracks.find(t=>t.id===a.track);const fail=(message:string)=>({history:h,message});
 if(!t)return fail('Columna desconocida');
 let next=h.nextId,items=[...t.intervals];
 const allowed=(d:string|null)=>d===null||t.drawings.includes(d);
 const free=(r:SheetRange,except?:number)=>validRange(m,r)&&items.every(e=>e.id===except||e.end<=r.start||e.start>=r.end);
 const put=(r:SheetRange,drawing:string|null)=>items.push({...r,drawing,id:next++});
 if(a.type==='insert'){
  if(!allowed(a.drawing)||!free(a.range))return fail('Asignación rechazada: rango ocupado, inválido o dibujo ajeno');
  put(a.range,a.drawing);
 }else if(a.type==='paste'){
  const c=a.clip,r={start:a.frame,end:a.frame+c.length};
  if(c.track!==t.id||!validInt(c.length)||!free(r))return fail('Pegado rechazado: requiere la misma columna y un rango libre');
  let prev=0;
  for(const e of c.intervals){if(!allowed(e.drawing)||!validInt(e.start)||!validInt(e.end)||e.start<prev||e.end<=e.start||e.end>c.length)return fail('Copia inválida');prev=e.end;put({start:a.frame+e.start,end:a.frame+e.end},e.drawing);}
  if(!c.intervals.length)return fail('La copia contiene únicamente huecos');
 }else{
  if(!validInt(a.frame)||a.frame<0||a.frame>=m.duration)return fail('Fotograma fuera de rango');
  const e=exposureAt(t,a.frame);if(!e)return fail('Selecciona una exposición, no un hueco');
  const i=items.findIndex(x=>x.id===e.id);
  if(a.type==='delete')items.splice(i,1);
  else if(a.type==='blank'||a.type==='substitute'){
   const drawing=a.type==='blank'?null:a.drawing;
   if(!allowed(drawing))return fail('Dibujo ajeno a la columna');
   if(drawing===e.drawing)return fail('Sin cambios');
   items[i]={...e,drawing};
  }else if(a.type==='resize'){
   if(e.end===a.end)return fail('Sin cambios');
   if(!free({start:e.start,end:a.end},e.id))return fail('Hold rechazado: límite o solapamiento');
   items[i]={...e,end:a.end};
  }else if(a.type==='split'){
   if(a.frame<=e.start||a.frame>=e.end)return fail('El corte debe estar dentro de la exposición');
   items[i]={...e,end:a.frame};put({start:a.frame,end:e.end},e.drawing);
  }else return fail('Operación desconocida');
 }
 if(items.length>4096||next>16385)return fail('Presupuesto experimental agotado');
 items.sort((a,b)=>a.start-b.start);
 const model={...m,tracks:m.tracks.map(x=>x.id===t.id?{...x,intervals:items}:x)};
 const states=[...h.states.slice(0,h.cursor+1),model].slice(-33);
 return {history:{states,cursor:states.length-1,nextId:next},message:'Edición de muestra confirmada'};
}

type Props={duration:number;frame:number;onSeek:(frame:number)=>void};
type State={history:SheetHistory;track:string;anchor:number;focus:number;drawing:string;clip:SheetClip|null;message:string};
export class XSheet extends React.Component<Props,State>{
 state:State={history:makeSheet(this.props.duration),track:'head',anchor:this.props.frame,focus:this.props.frame,drawing:'H1',clip:null,message:'Muestra local · no modifica el documento'};
 componentDidUpdate(prev:Props){if(prev.duration!==this.props.duration){this.setState({history:makeSheet(this.props.duration),anchor:this.props.frame,focus:this.props.frame,clip:null,message:'Duración cambiada · muestra reiniciada'});}else if(prev.frame!==this.props.frame&&this.state.focus!==this.props.frame)this.setState({anchor:this.props.frame,focus:this.props.frame});}
 select=(track:string,frame:number,extend=false)=>{const t=currentSheet(this.state.history).tracks.find(t=>t.id===track);if(!t||!validInt(frame)||frame<1||frame>this.props.duration)return;this.setState(s=>({track,focus:frame,anchor:extend&&s.track===track?s.anchor:frame,drawing:s.track===track?s.drawing:t.drawings[0]}));this.props.onSeek(frame);};
 edit=(a:SheetEdit)=>this.setState(s=>{const r=editSheet(s.history,a);return {history:r.history,message:r.message};});
 copy=()=>this.setState(s=>({clip:copySheetRange(currentSheet(s.history),s.track,selectedRange(s.anchor,s.focus)),message:'Rango copiado a portapapeles local'}));
 history=(delta:-1|1)=>this.setState(s=>({history:moveSheetHistory(s.history,delta),message:delta===-1?'Deshacer local':'Rehacer local'}));
 render(){const s=this.state,m=currentSheet(s.history),t=m.tracks.find(t=>t.id===s.track)!,range=selectedRange(s.anchor,s.focus),frame=this.props.frame-1,e=exposureAt(t,frame),hold=exposureAt(t,s.anchor-1),offset=Math.floor(frame/PAGE_SIZE)*PAGE_SIZE,count=Math.min(PAGE_SIZE,m.duration-offset);return <div className="time-v8 xsheet" onKeyDown={ev=>{if((ev.target as HTMLElement).matches('input,select'))return;const mod=ev.ctrlKey||ev.metaKey;if(mod&&['z','y','c','v'].includes(ev.key.toLowerCase())){ev.preventDefault();ev.stopPropagation();switch(ev.key.toLowerCase()){case 'z':this.history(ev.shiftKey?1:-1);break;case 'y':this.history(1);break;case 'c':this.copy();break;case 'v':if(s.clip)this.edit({type:'paste',track:s.track,frame,clip:s.clip});break;}}}}>
 <div className="time-toolbar"><strong>P11 · X-Sheet experimental</strong><Button icon="prev" iconOnly title="Bloque anterior" disabled={!offset} onClick={()=>this.select(s.track,Math.max(1,offset-PAGE_SIZE+1))}/><Button icon="next" iconOnly title="Bloque siguiente" disabled={offset+count>=m.duration} onClick={()=>this.select(s.track,offset+count+1)}/><select aria-label="Dibujo de la columna" value={s.drawing} onChange={ev=>this.setState({drawing:ev.target.value})}>{t.drawings.map(d=><option key={d}>{d}</option>)}</select><Button onClick={()=>this.edit({type:'insert',track:s.track,range,drawing:s.drawing})}>Asignar rango</Button><Button onClick={()=>this.edit({type:'insert',track:s.track,range,drawing:null})}>Insertar vacío</Button><Button disabled={!e} onClick={()=>this.edit({type:'substitute',track:s.track,frame,drawing:s.drawing})}>Sustituir</Button><Button disabled={!hold} title="Ajustar la exposición del ancla hasta el último fotograma seleccionado" onClick={()=>this.edit({type:'resize',track:s.track,frame:s.anchor-1,end:range.end})}>Hold hasta fin</Button><Button disabled={!e||e.start===frame} onClick={()=>this.edit({type:'split',track:s.track,frame})}>Dividir</Button><Button disabled={!e} onClick={()=>this.edit({type:'blank',track:s.track,frame})}>Vaciar</Button><Button disabled={!e} onClick={()=>this.edit({type:'delete',track:s.track,frame})}>Quitar intervalo</Button><Button onClick={this.copy}>Copiar</Button><Button disabled={!s.clip||s.clip.track!==s.track} onClick={()=>s.clip&&this.edit({type:'paste',track:s.track,frame,clip:s.clip})}>Pegar</Button><Button disabled={!s.history.cursor} onClick={()=>this.history(-1)}>Undo local</Button><Button disabled={s.history.cursor===s.history.states.length-1} onClick={()=>this.history(1)}>Redo local</Button></div>
 <div className="time-scroll xsheet-scroll"><table className="xsheet-grid" aria-label="Hoja de exposición de muestra"><thead><tr><th scope="col">Frame</th>{m.tracks.map(t=><th key={t.id} scope="col">{t.name}</th>)}</tr></thead><tbody>{Array.from({length:count},(_,j)=>offset+j).map(f=><tr key={f} className={f===frame?'xsheet-playhead':''}><th scope="row">{f+1}</th>{m.tracks.map(t=>{const e=exposureAt(t,f),active=t.id===s.track&&range.start<=f&&f<range.end;const label=!e?'Hueco':e.drawing===null?'Vacío explícito':e.drawing+(e.start===f?'':' (hold)');return <td key={t.id}><button type="button" aria-label={`${t.name}, fotograma ${f+1}: ${label}`} aria-pressed={active} title={label} className={`xsheet-cell ${!e?'gap':e.drawing===null?'blank':'drawing'} ${active?'selected':''}`} onClick={ev=>this.select(t.id,f+1,ev.shiftKey)}>{!e?'·':e.drawing===null?(e.start===f?'×':'│'):e.start===f?e.drawing:'│'}</button></td>})}</tr>)}</tbody></table></div>
 <small role="status">{s.message} · {t.name} · {range.start+1}–{range.end} · Shift+clic: rango · × vacío, · hueco, │ hold. Sin enlace al lienzo.</small></div>}
}
