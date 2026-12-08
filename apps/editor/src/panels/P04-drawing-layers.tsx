import React from 'react';
import {Button} from '../../../../packages/editor-ui/src/Button.tsx';
export const artKinds=['Underlay','ColorArt','LineArt','Overlay'] as const;
export type ArtKind=typeof artKinds[number];
export type ArtSurface={kind:ArtKind;visible:boolean;locked:boolean};
export type ArtSetup={layers:ArtSurface[];active:ArtKind;fillReference:ArtKind};
export type ArtAction={type:'active'|'reference'|'visible'|'locked';kind:ArtKind}|{type:'swap'};
export const artDefaults=():ArtSetup=>({layers:artKinds.map(kind=>({kind,visible:true,locked:false})),active:'LineArt',fillReference:'LineArt'});
export function artEditable(s:ArtSetup,kind:ArtKind):boolean {return s.layers.some(l=>l.kind===kind&&l.visible&&!l.locked);}
export function referenceAvailable(s:ArtSetup):boolean {return s.layers.some(l=>l.kind===s.fillReference&&l.visible);}
/** Session configuration only. Not a document mutation or a scene layer. */
export function updateArt(s:ArtSetup,a:ArtAction):ArtSetup{
 if(a.type==='swap'){
  if(!artEditable(s,'LineArt')||!artEditable(s,'ColorArt'))return s;
  const layers=[...s.layers];[layers[1],layers[2]]=[layers[2],layers[1]];return {...s,layers};
 }
 if(!artKinds.includes(a.kind))return s;
 switch(a.type){
  case 'active':return s.active===a.kind?s:{...s,active:a.kind};
  case 'reference':return s.fillReference===a.kind?s:{...s,fillReference:a.kind};
  case 'visible':case 'locked':return {...s,layers:s.layers.map(l=>l.kind===a.kind?{...l,[a.type]:!l[a.type]}:l)};
  default:return s;
 }
}
const names:Record<ArtKind,string>={Underlay:'Underlay',ColorArt:'Color Art',LineArt:'Line Art',Overlay:'Overlay'};
export class DrawingLayers extends React.Component<{}, {setup:ArtSetup}>{
 state={setup:artDefaults()};
 change=(a:ArtAction)=>this.setState(s=>({setup:updateArt(s.setup,a)}));
 render(){const s=this.state.setup;return <div className="inspector-v3"><div className="property-group-title">Superficies de dibujo <span>P04 · Experimental</span></div><small>Configuración de prueba independiente del documento. No cambia el lienzo ni las capas de escena.</small><div className="property-group-title">Orden superior → inferior</div>{[...s.layers].reverse().map(l=><div key={l.kind} className="property-row"><Button active={s.active===l.kind} onClick={()=>this.change({type:'active',kind:l.kind})}>{names[l.kind]}</Button><Button active={l.visible} title={`${l.visible?'Ocultar':'Mostrar'} ${names[l.kind]}`} onClick={()=>this.change({type:'visible',kind:l.kind})}>{l.visible?'Visible':'Oculta'}</Button><Button active={l.locked} title={`${l.locked?'Desbloquear':'Bloquear'} ${names[l.kind]}`} onClick={()=>this.change({type:'locked',kind:l.kind})}>{l.locked?'Bloq.':'Libre'}</Button></div>)}<Button disabled={!artEditable(s,'LineArt')||!artEditable(s,'ColorArt')} onClick={()=>this.change({type:'swap'})}>Intercambiar Line / Color</Button><div className="property-group-title">Referencia de relleno</div><select aria-label="Referencia de relleno" value={s.fillReference} onChange={e=>this.change({type:'reference',kind:e.target.value as ArtKind})}>{artKinds.map(k=><option key={k} value={k}>{names[k]}</option>)}</select><small role="status">Activa: {names[s.active]} · {artEditable(s,s.active)?'Editable en modelo':'No editable en modelo'}. Referencia {referenceAvailable(s)?'visible':'oculta'}.</small><Button onClick={()=>this.setState({setup:artDefaults()})}>Restablecer configuración</Button><small>HIE-012, pertenencia real de geometría, persistencia, fill entre superficies y composición visual pendientes.</small></div>}
}
