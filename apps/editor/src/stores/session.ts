// UI session preferences only. No document, engine state or undo history here.
export type DockSide = 'left' | 'right' | 'bottom';
export type TabDock = 'right' | 'bottom';
export const dockTabIds = {right:['properties','library','scenes','outliner','alignment','navigator','colors','brushes','drawing-layers'], bottom:['timeline','sheet','curves','history','diagnostics']} as const;
export type DockLayout = {
  sizes: Record<DockSide, number | null>;
  collapsed: Record<DockSide, boolean>;
  tabs: Record<TabDock, string[]>;
  active: Record<TabDock, string | null>;
};
const STORAGE_KEY = 'flush.ui.docks.v1';
export const defaultLayout = (): DockLayout => ({sizes:{left:null,right:null,bottom:null},collapsed:{left:false,right:false,bottom:false},tabs:{right:dockTabIds.right.filter(id=>id!=='colors'&&id!=='brushes'&&id!=='drawing-layers'),bottom:[...dockTabIds.bottom]},active:{right:'properties',bottom:'timeline'}});
export function normalizeLayout(value: unknown): DockLayout {
  const d = defaultLayout();
  if (!value || typeof value !== 'object') return d;
  const v = value as Partial<DockLayout>;
  for (const side of ['left','right','bottom'] as DockSide[]) {
    const size = v.sizes?.[side];
    if (typeof size === 'number' && Number.isFinite(size) && size > 0) d.sizes[side] = Math.min(10000,size);
    if (typeof v.collapsed?.[side] === 'boolean') d.collapsed[side] = v.collapsed[side];
  }
  for (const side of ['right','bottom'] as TabDock[]) {
    const allowed: readonly string[] = dockTabIds[side];
    if (Array.isArray(v.tabs?.[side])) d.tabs[side] = [...new Set(v.tabs[side].filter(x=>typeof x==='string' && allowed.includes(x)))];
    const active = v.active?.[side];
    d.active[side] = active && d.tabs[side].includes(active) ? active : d.tabs[side][0] ?? null;
    if (!d.tabs[side].length) d.collapsed[side] = true;
  }
  return d;
}
export function loadLayout(): DockLayout {
  try {return normalizeLayout(JSON.parse(localStorage.getItem(STORAGE_KEY) || 'null'))} catch {return defaultLayout()}
}
export function saveLayout(layout: DockLayout): boolean {
  try {localStorage.setItem(STORAGE_KEY, JSON.stringify(layout));return true} catch {return false}
}
export function openTab(layout:DockLayout, side:TabDock,id:string):DockLayout {
  if (!(dockTabIds[side] as readonly string[]).includes(id)) return layout;
  return {...layout,tabs:{...layout.tabs,[side]:layout.tabs[side].includes(id)?layout.tabs[side]:[...layout.tabs[side],id]},active:{...layout.active,[side]:id},collapsed:{...layout.collapsed,[side]:false}};
}
export function closeTab(layout:DockLayout, side:TabDock,id:string):DockLayout {
  const index=layout.tabs[side].indexOf(id); if(index<0)return layout;
  const tabs=layout.tabs[side].filter(x=>x!==id);
  return {...layout,tabs:{...layout.tabs,[side]:tabs},active:{...layout.active,[side]:layout.active[side]===id?tabs[Math.min(index,tabs.length-1)]??null:layout.active[side]},collapsed:{...layout.collapsed,[side]:tabs.length?layout.collapsed[side]:true}};
}
export function reorderTab(layout:DockLayout,side:TabDock,from:string,to:string):DockLayout {
  const tabs=[...layout.tabs[side]],a=tabs.indexOf(from),b=tabs.indexOf(to);
  if(a<0||b<0||a===b)return layout;
  tabs.splice(a,1);tabs.splice(b,0,from);
  return {...layout,tabs:{...layout.tabs,[side]:tabs}};
}
export function toggleDock(layout:DockLayout, side:DockSide):DockLayout {
  if(side!=='left'&&layout.collapsed[side]&&!layout.tabs[side].length) return openTab(layout,side,dockTabIds[side][0]);
  return {...layout,collapsed:{...layout.collapsed,[side]:!layout.collapsed[side]}};
}
export const RAIL=36, GUTTER=10;
const clamp=(v:number,min:number,max:number)=>Math.min(Math.max(v,min),Math.max(min,max));
export type DockMetrics={left:number;right:number;bottom:number;leftMin:number;rightMin:number;bottomMin:number;leftMax:number;rightMax:number;bottomMax:number};
// Size preferences stay unchanged when a smaller window temporarily clamps them.
export function measureLayout(layout:DockLayout,width:number,height:number,focus=false):DockMetrics {
  const w=Math.max(0,width),h=Math.max(0,height);
  const centerMin=w>=900?320:Math.min(260,Math.round(w*.35));
  const available=Math.max(0,w-centerMin-2*GUTTER);
  const leftMin=Math.min(260,Math.max(0,Math.floor(available*.48)));
  const rightMin=Math.min(250,Math.max(0,available-leftMin));
  const leftDefault=clamp(w*.222,270,375),rightDefault=clamp(w*.22,250,365);
  const lmin=layout.collapsed.left?RAIL:leftMin,rmin=layout.collapsed.right?RAIL:rightMin;
  const left=layout.collapsed.left?RAIL:clamp(layout.sizes.left??leftDefault,lmin,Math.min(620,available-rmin));
  const right=layout.collapsed.right?RAIL:clamp(layout.sizes.right??rightDefault,rmin,Math.min(600,available-left));
  const bottomMin=Math.min(190,Math.floor(h*.40));
  const bottomMax=Math.max(bottomMin,h-Math.min(260,Math.round(h*.45))-GUTTER);
  const bottom=layout.collapsed.bottom?RAIL:clamp(layout.sizes.bottom??h*.35,bottomMin,bottomMax);
  return {left:focus?0:left,right:focus?0:right,bottom:focus?0:bottom,leftMin,rightMin,bottomMin,leftMax:Math.max(leftMin,Math.min(620,available-right)),rightMax:Math.max(rightMin,Math.min(600,available-left)),bottomMax};
}

// Ephemeral presentation fixtures only; never serialized as a .flush document.
export type SceneSettings = {name:string;width:number;height:number;fps:number;duration:number};
export type MockScene = SceneSettings & {id:string};
export type SceneList = {items:MockScene[];active:string;next:number};
export const sceneDefaults:SceneSettings={name:'Escena 1',width:1920,height:1080,fps:24,duration:120};
export function validScene(s:SceneSettings):boolean {
 return typeof s.name==='string'&&!!s.name.trim()&&s.name.trim().length<=80&&Number.isInteger(s.width)&&s.width>=1&&s.width<=16384&&Number.isInteger(s.height)&&s.height>=1&&s.height<=16384&&Number.isFinite(s.fps)&&s.fps>=1&&s.fps<=240&&Number.isInteger(s.duration)&&s.duration>=1&&s.duration<=100000;
}
export function initialScenes(settings:SceneSettings=sceneDefaults):SceneList {return {items:[{...settings,id:'s1'}],active:'s1',next:2}}
export const activeScene=(list:SceneList)=>list.items.find(x=>x.id===list.active)!;
export function addScene(list:SceneList,settings:SceneSettings):SceneList {if(!validScene(settings))return list;const id='s'+list.next;return {items:[...list.items,{...settings,name:settings.name.trim(),id}],active:id,next:list.next+1}}
export function updateScene(list:SceneList,id:string,settings:SceneSettings):SceneList {if(!validScene(settings)||!list.items.some(x=>x.id===id))return list;return {...list,items:list.items.map(x=>x.id===id?{...settings,name:settings.name.trim(),id}:x)}}
export function selectScene(list:SceneList,id:string):SceneList {return list.items.some(x=>x.id===id)?{...list,active:id}:list}
export function duplicateScene(list:SceneList,id:string):SceneList {const source=list.items.find(x=>x.id===id);return source?addScene(list,{...source,name:source.name.slice(0,72)+' copia'}):list}
export function removeScene(list:SceneList,id:string):SceneList {const index=list.items.findIndex(x=>x.id===id);if(index<0||list.items.length<=1)return list;const items=list.items.filter(x=>x.id!==id);return {...list,items,active:list.active===id?items[Math.min(index,items.length-1)].id:list.active}}
export function moveScene(list:SceneList,id:string,delta:number):SceneList {const items=[...list.items],i=items.findIndex(x=>x.id===id),j=i+delta;if(i<0||!Number.isInteger(delta)||j<0||j>=items.length||j===i)return list;items.splice(j,0,...items.splice(i,1));return {...list,items}}

// P03 presentation fixtures; no spatial transforms, engine IDs or persisted content.
export type TreeKind='layer'|'group'|'object';
export type TreeNode={id:string;parent:string|null;kind:TreeKind;name:string;icon:string;visible:boolean;locked:boolean};
export type MockHierarchy={nodes:TreeNode[];selected:string[];expanded:string[];context:string|null;solo:string|null;anchor:string|null};
export function initialHierarchy():MockHierarchy {
 const n=(id:string,parent:string|null,kind:TreeKind,name:string,icon:string):TreeNode=>({id,parent,kind,name,icon,visible:true,locked:false});
 return {nodes:[n('background',null,'layer','Fondo','layers'),n('city','background','object','Ciudad','image'),n('character',null,'layer','Personaje','layers'),n('person','character','group','Personaje','folder'),n('head','person','group','Cabeza','folder'),n('eye-l','head','object','Ojo izquierdo','eye'),n('eye-r','head','object','Ojo derecho','eye'),n('mouth','head','object','Boca','shape'),n('body','person','object','Cuerpo','shape'),n('arm','person','group','Brazo','folder'),n('hand','arm','object','Mano','hand'),n('camera',null,'layer','Cámara','camera'),n('cam','camera','object','Cámara 1','camera')],selected:[],expanded:['character','person','head','arm'],context:null,solo:null,anchor:null};
}
export const treeNode=(h:MockHierarchy,id:string|null)=>h.nodes.find(n=>n.id===id);
export function treePath(h:MockHierarchy,id:string|null):TreeNode[]{const path:TreeNode[]=[];const seen=new Set<string>();let cur=treeNode(h,id);while(cur&&!seen.has(cur.id)){seen.add(cur.id);path.unshift(cur);cur=treeNode(h,cur.parent)}return path}
export const treeLocked=(h:MockHierarchy,id:string)=>treePath(h,id).some(n=>n.locked);
export const treeVisible=(h:MockHierarchy,id:string)=>{const p=treePath(h,id);return p.every(n=>n.visible)&&(!h.solo||p.some(n=>n.id===h.solo))};
export function treeRows(h:MockHierarchy,filter=''):{node:TreeNode;depth:number}[]{
 const q=filter.trim().toLocaleLowerCase();const rows:{node:TreeNode;depth:number}[]=[];
 const include=(n:TreeNode):boolean=>!q||n.name.toLocaleLowerCase().includes(q)||h.nodes.some(c=>c.parent===n.id&&include(c));
 const walk=(parent:string|null,depth:number,matched=false)=>{for(const n of h.nodes.filter(x=>x.parent===parent)){if(!matched&&!include(n))continue;rows.push({node:n,depth});if(n.kind!=='object'&&(q||h.expanded.includes(n.id)))walk(n.id,depth+1,matched||!!q&&n.name.toLocaleLowerCase().includes(q))}};walk(h.context,0);return rows;
}
export function selectTree(h:MockHierarchy,id:string,mode:'replace'|'toggle'|'range'='replace',visibleIds=treeRows(h).map(r=>r.node.id)):MockHierarchy{
 if(!visibleIds.includes(id))return h;let selected=[id];if(mode==='toggle')selected=h.selected.includes(id)?h.selected.filter(x=>x!==id):[...h.selected,id];if(mode==='range'&&h.anchor&&visibleIds.includes(h.anchor)){const a=visibleIds.indexOf(h.anchor),b=visibleIds.indexOf(id);selected=visibleIds.slice(Math.min(a,b),Math.max(a,b)+1)}return {...h,selected,anchor:mode==='range'&&h.anchor?h.anchor:id};
}
export function toggleTreeExpanded(h:MockHierarchy,id:string):MockHierarchy{if(treeNode(h,id)?.kind==='object'||!treeNode(h,id))return h;return {...h,expanded:h.expanded.includes(id)?h.expanded.filter(x=>x!==id):[...h.expanded,id]}}
export function enterTree(h:MockHierarchy,id:string|null):MockHierarchy{if(id!==null&&(!treeNode(h,id)||treeNode(h,id)?.kind==='object'))return h;return {...h,context:id,selected:[],anchor:null}}
export function renameTree(h:MockHierarchy,id:string,name:string):MockHierarchy{const n=treeNode(h,id),clean=name.trim();if(!n||treeLocked(h,id)||!clean||clean.length>80||n.name===clean)return h;return {...h,nodes:h.nodes.map(x=>x.id===id?{...x,name:clean}:x)}}
export function toggleTreeFlag(h:MockHierarchy,id:string,flag:'visible'|'locked'):MockHierarchy{const n=treeNode(h,id);if(!n)return h;return {...h,nodes:h.nodes.map(x=>x.id===id?{...x,[flag]:!x[flag]}:x)}}
export function toggleTreeSolo(h:MockHierarchy,id:string):MockHierarchy{if(treeNode(h,id)?.kind!=='layer')return h;return {...h,solo:h.solo===id?null:id}}
export type TreeDrop='before'|'inside'|'after';
export function canDropTree(h:MockHierarchy,id:string,target:string,position:TreeDrop):boolean{
 const src=treeNode(h,id),dst=treeNode(h,target);if(!src||!dst||id===target||treeLocked(h,id)||treeLocked(h,target))return false;
 const parent=position==='inside'?dst.id:dst.parent;const p=treeNode(h,parent);
 if(position==='inside'&&dst.kind==='object')return false;
 if(src.kind==='layer'?parent!==null:!p||p.kind==='object')return false;
 return !treePath(h,parent).some(x=>x.id===id);
}
export function dropTree(h:MockHierarchy,id:string,target:string,position:TreeDrop):MockHierarchy{
 if(!canDropTree(h,id,target,position))return h;const src=treeNode(h,id)!,dst=treeNode(h,target)!;const parent=position==='inside'?dst.id:dst.parent;const nodes=h.nodes.filter(x=>x.id!==id);let index=nodes.findIndex(x=>x.id===target);if(position==='after')index++;if(position==='inside'){const siblings=nodes.filter(x=>x.parent===parent);index=siblings.length?nodes.findIndex(x=>x.id===siblings[siblings.length-1].id)+1:index+1}nodes.splice(index,0,{...src,parent});return {...h,nodes,expanded:position==='inside'&&!h.expanded.includes(target)?[...h.expanded,target]:h.expanded};
}
export function moveTree(h:MockHierarchy,id:string,delta:-1|1):MockHierarchy{const n=treeNode(h,id);if(!n)return h;const siblings=h.nodes.filter(x=>x.parent===n.parent);const other=siblings[siblings.findIndex(x=>x.id===id)+delta];return other?dropTree(h,id,other.id,delta<0?'before':'after'):h}

// V0.0.7: UI-only camera and guide fixtures. Scene units, not authored geometry.
export type Point={x:number;y:number};
export type ViewSize={width:number;height:number};
export type Guide={id:number;axis:'x'|'y';position:number};
export type ViewMock={zoom:number;offset:Point;angle:number;grid:boolean;rulers:boolean;showGuides:boolean;snap:boolean;snapGrid:boolean;snapGuides:boolean;spacing:number;tolerance:number;guideAxis:'x'|'y';anchor:'Cursor'|'Centro';step:number;guides:Guide[];nextGuide:number};
export const defaultView=():ViewMock=>({zoom:100,offset:{x:0,y:0},angle:0,grid:false,rulers:false,showGuides:true,snap:true,snapGrid:true,snapGuides:true,spacing:100,tolerance:8,guideAxis:'y',anchor:'Cursor',step:10,guides:[],nextGuide:1});
export const viewScale=(view:ViewMock,box:ViewSize,scene:ViewSize)=>Math.max(.00001,Math.min(Math.max(1,box.width-48)/scene.width,Math.max(1,box.height-48)/scene.height)*view.zoom/100);
const rotatePoint=(p:Point,angle:number):Point=>{const a=angle*Math.PI/180,c=Math.cos(a),s=Math.sin(a);return {x:p.x*c-p.y*s,y:p.x*s+p.y*c}};
export function sceneToScreen(p:Point,v:ViewMock,b:ViewSize,s:ViewSize):Point{const k=viewScale(v,b,s),r=rotatePoint({x:p.x-s.width/2-v.offset.x,y:p.y-s.height/2-v.offset.y},v.angle);return {x:b.width/2+r.x*k,y:b.height/2+r.y*k}}
export function screenToScene(p:Point,v:ViewMock,b:ViewSize,s:ViewSize):Point{const k=viewScale(v,b,s),r=rotatePoint({x:(p.x-b.width/2)/k,y:(p.y-b.height/2)/k},-v.angle);return {x:r.x+s.width/2+v.offset.x,y:r.y+s.height/2+v.offset.y}}
export function panView(v:ViewMock,delta:Point,b:ViewSize,s:ViewSize):ViewMock{const k=viewScale(v,b,s),r=rotatePoint({x:delta.x/k,y:delta.y/k},-v.angle);return {...v,offset:{x:v.offset.x-r.x,y:v.offset.y-r.y}}}
export function zoomView(v:ViewMock,zoom:number,b:ViewSize,s:ViewSize,anchor?:Point):ViewMock{if(!Number.isFinite(zoom))return v;const next={...v,zoom:Math.round(clamp(zoom,10,400))};if(!anchor)return next;const a=screenToScene(anchor,v,b,s),z=screenToScene(anchor,next,b,s);return {...next,offset:{x:v.offset.x+a.x-z.x,y:v.offset.y+a.y-z.y}}}
export const fitView=(v:ViewMock):ViewMock=>({...v,zoom:100,offset:{x:0,y:0},angle:0});
export const viewCorners=(v:ViewMock,b:ViewSize,s:ViewSize)=>[{x:0,y:0},{x:b.width,y:0},{x:b.width,y:b.height},{x:0,y:b.height}].map(p=>screenToScene(p,v,b,s));
export function snapGuide(v:ViewMock,axis:'x'|'y',pos:number,b:ViewSize,s:ViewSize,ignore?:number):number{if(!v.snap)return Math.round(pos*10)/10;const candidates:number[]=[];if(v.snapGrid&&v.grid)candidates.push(Math.round(pos/v.spacing)*v.spacing);if(v.snapGuides&&v.showGuides)candidates.push(...v.guides.filter(g=>g.axis===axis&&g.id!==ignore).map(g=>g.position));const nearest=candidates.sort((a,b)=>Math.abs(a-pos)-Math.abs(b-pos))[0];return nearest!==undefined&&Math.abs(nearest-pos)*viewScale(v,b,s)<=v.tolerance?nearest:Math.round(pos*10)/10}
export function putGuide(v:ViewMock,axis:'x'|'y',position:number,id?:number):ViewMock{if(!Number.isFinite(position))return v;if(id!==undefined)return {...v,guides:v.guides.map(g=>g.id===id?{...g,position}:g)};return {...v,showGuides:true,guides:[...v.guides,{id:v.nextGuide,axis,position}],nextGuide:v.nextGuide+1}}
export type AlignRect={id:string;x:number;y:number;w:number;h:number};
export type AlignReference='selection'|'scene'|'key';
export const alignmentSample=():AlignRect[]=>[{id:'A',x:26,y:26,w:35,h:28},{id:'B',x:100,y:65,w:48,h:37},{id:'C',x:181,y:39,w:29,h:48}];
export function alignPreview(items:AlignRect[],axis:'x'|'y',edge:'start'|'center'|'end',ref:AlignReference,key:string):AlignRect[]{if(!items.length)return items;const dim=axis==='x'?'w':'h';const start=ref==='scene'?0:ref==='key'?(items.find(i=>i.id===key)??items[0])[axis]:Math.min(...items.map(i=>i[axis]));const end=ref==='scene'?(axis==='x'?240:130):ref==='key'?start+(items.find(i=>i.id===key)??items[0])[dim]:Math.max(...items.map(i=>i[axis]+i[dim]));return items.map(i=>({...i,[axis]:edge==='start'?start:edge==='end'?end-i[dim]:(start+end-i[dim])/2}))}
export function distributePreview(items:AlignRect[],axis:'x'|'y',gap:number|null,ref:AlignReference='selection',reverse=false):AlignRect[]{if(items.length<2)return items;const dim=axis==='x'?'w':'h',sorted=[...items].sort((a,b)=>a[axis]-b[axis]);const start=ref==='scene'?0:Math.min(...items.map(i=>i[axis]));const end=ref==='scene'?(axis==='x'?240:130):Math.max(...items.map(i=>i[axis]+i[dim]));if(reverse)sorted.reverse();const g=gap??(end-start-items.reduce((sum,i)=>sum+i[dim],0))/(items.length-1);let p=start;const coords=new Map<string,number>();for(const i of sorted){coords.set(i.id,p);p+=i[dim]+g}return items.map(i=>({...i,[axis]:coords.get(i.id)!}))}

// P10/P12: ephemeral sample data only. Not an animation evaluator or document model.
export type MockInterpolation='linear'|'step'|'bezier';
export type MockKey={frame:number;value:number;mode:MockInterpolation;inSlope:number;outSlope:number};
export type MockTrack={id:string;name:string;unit:string;color:string;keys:MockKey[]};
export type MockTime={frame:number;range:[number,number];selectionRange:[number,number]|null;anchor:number;zoom:number;loop:boolean;autoKey:boolean;onion:boolean;expanded:string[];track:string;selected:number[];tracks:MockTrack[]};
export const timeFrame=(n:number,duration:number)=>Math.max(1,Math.min(Math.max(1,duration),Math.round(Number.isFinite(n)?n:1)));
const mockKey=(frame:number,value:number):MockKey=>({frame,value,mode:'linear',inSlope:0,outSlope:0});
export function initialTime(duration=120):MockTime{
 const keys=(pairs:number[][])=>pairs.filter(p=>p[0]<=duration).map(p=>mockKey(p[0],p[1]));
 return {frame:timeFrame(12,duration),range:[1,timeFrame(24,duration)],selectionRange:null,anchor:1,zoom:100,loop:false,autoKey:false,onion:false,expanded:['hand'],track:'hand.x',selected:[],tracks:[
 {id:'hand.x',name:'Posición X',unit:'px',color:'#ffe35a',keys:keys([[1,0],[6,35],[12,100],[18,45],[24,0]])},
 {id:'hand.r',name:'Rotación',unit:'°',color:'#8ecbfa',keys:keys([[1,0],[12,25],[24,0]])},
 {id:'hand.o',name:'Opacidad',unit:'%',color:'#c6a4ed',keys:keys([[1,100],[24,100]])},
 {id:'character.x',name:'Posición X',unit:'px',color:'#ffe35a',keys:keys([[1,0],[12,20],[24,0]])},
 {id:'background.o',name:'Opacidad',unit:'%',color:'#c6a4ed',keys:keys([[1,100],[24,100]])}]};
}
export function normalizeTime(t:MockTime,duration:number):MockTime{
 const f=(n:number)=>timeFrame(n,duration);const tracks=t.tracks.map(tr=>({...tr,keys:tr.keys.filter(k=>k.frame<=duration)}));
 return {...t,frame:f(t.frame),anchor:f(t.anchor),range:[f(t.range[0]),f(t.range[1])],selectionRange:t.selectionRange?[f(t.selectionRange[0]),f(t.selectionRange[1])]:null,tracks,selected:t.selected.filter(n=>tracks.find(tr=>tr.id===t.track)?.keys.some(k=>k.frame===n))};
}
export function selectTime(t:MockTime,id:string,frame:number,duration:number,mode:'single'|'toggle'|'range'='single'):MockTime{
 frame=timeFrame(frame,duration);const tr=t.tracks.find(x=>x.id===id);if(!tr)return t;
 const same=t.track===id,has=tr.keys.some(k=>k.frame===frame),anchor=same?t.anchor:frame;
 const range:[number,number]=[Math.min(anchor,frame),Math.max(anchor,frame)];
 const selected=mode==='range'?tr.keys.filter(k=>k.frame>=range[0]&&k.frame<=range[1]).map(k=>k.frame):mode==='toggle'&&same?(has?(t.selected.includes(frame)?t.selected.filter(n=>n!==frame):[...t.selected,frame]):t.selected):has?[frame]:[];
 return {...t,track:id,frame,anchor:mode==='range'?anchor:frame,selected,selectionRange:mode==='range'?range:null};
}
export function editMockKey(t:MockTime,id:string,frame:number,patch:Partial<MockKey>,duration:number):MockTime{
 const tr=t.tracks.find(x=>x.id===id),old=tr?.keys.find(k=>k.frame===frame);if(!tr||!old)return t;
 const nextFrame=timeFrame(patch.frame??frame,duration);if(nextFrame!==frame&&tr.keys.some(k=>k.frame===nextFrame))return t;
 const value=patch.value??old.value;if(!Number.isFinite(value))return t;
 const next={...old,...patch,frame:nextFrame,value:tr.unit==='%'?Math.max(0,Math.min(100,value)):Math.max(-100000,Math.min(100000,value))};
 return {...t,frame:nextFrame,anchor:t.anchor===frame?nextFrame:t.anchor,selected:t.track===id?t.selected.map(n=>n===frame?nextFrame:n):t.selected,tracks:t.tracks.map(x=>x.id===id?{...x,keys:x.keys.map(k=>k.frame===frame?next:k).sort((a,b)=>a.frame-b.frame)}:x)};
}
export function insertMockKey(t:MockTime,id:string,frame:number,duration:number):MockTime{
 const tr=t.tracks.find(x=>x.id===id);if(!tr)return t;frame=timeFrame(frame,duration);if(tr.keys.some(k=>k.frame===frame))return selectTime(t,id,frame,duration);
 const value=[...tr.keys].reverse().find(k=>k.frame<frame)?.value??tr.keys[0]?.value??0;
 return selectTime({...t,tracks:t.tracks.map(x=>x.id===id?{...x,keys:[...x.keys,mockKey(frame,value)].sort((a,b)=>a.frame-b.frame)}:x)},id,frame,duration);
}
export function deleteMockKeys(t:MockTime):MockTime{return {...t,selected:[],tracks:t.tracks.map(x=>x.id===t.track?{...x,keys:x.keys.filter(k=>!t.selected.includes(k.frame))}:x)}}
export function setMockMode(t:MockTime,mode:MockInterpolation):MockTime{return {...t,tracks:t.tracks.map(x=>x.id===t.track?{...x,keys:x.keys.map(k=>t.selected.includes(k.frame)?{...k,mode}:k)}:x)}}
export function stepMockTime(t:MockTime,delta=1):MockTime{const [a,b]=t.range;const frame=t.frame<a||t.frame>b?a:Math.min(b,t.frame+delta);return {...t,frame:t.loop&&t.frame>=b?a:frame}}

// Workspace preferences are UI-only. The legacy dock key is migrated once.
export const workspaceIds=['drawing','animation','rigging','compositing','scene','scripting'] as const;
export type WorkspaceId=typeof workspaceIds[number];
export type UIPreferences={scale:90|100|110;density:'compact'|'comfortable';shortcuts:boolean;focusOutline:boolean};
export type WorkspacePreferences={active:WorkspaceId;layouts:Record<WorkspaceId,DockLayout>;ui:UIPreferences};
export const workspacePresets:Record<WorkspaceId,{right:string[];bottom:string[];groups:string[];pending:string[]}>= {
 drawing:{right:['properties','alignment','navigator','library'],bottom:['timeline','history'],groups:['drawing','appearance','selection','view','rig'],pending:['P04 · Capas de dibujo']},
 animation:{right:['properties','library','scenes','outliner','alignment','navigator'],bottom:['timeline','sheet','curves','history','diagnostics'],groups:['selection','drawing','appearance','rig','view'],pending:['P13 · Sustituciones']},
 rigging:{right:['outliner','properties','library'],bottom:['timeline','curves','history'],groups:['rig','selection','view','drawing','appearance'],pending:['P15 · Esqueleto','P16 · Deformadores','P17 · Restricciones','P18 · Controladores']},
 compositing:{right:['properties','outliner','library'],bottom:['timeline','diagnostics','history'],groups:['appearance','selection','view','drawing','rig'],pending:['P14 · Grafo de nodos','P19 · Efectos y materiales','P20 · Partículas']},
 scene:{right:['scenes','outliner','navigator','properties'],bottom:['timeline','history','diagnostics'],groups:['view','selection','drawing','appearance','rig'],pending:['P21 · Cámaras','P22 · Audio']},
 scripting:{right:['properties','library','outliner'],bottom:['diagnostics','history'],groups:['selection','view','drawing','appearance','rig'],pending:['P23 · Expresiones y scripts','P14 · Grafo de nodos']}
};
export function workspaceLayout(id:WorkspaceId):DockLayout {const p=workspacePresets[id],d=defaultLayout();return {...d,tabs:{right:[...p.right],bottom:[...p.bottom]},active:{right:p.right[0],bottom:p.bottom[0]}}}
export const defaultUIPreferences=():UIPreferences=>({scale:100,density:'comfortable',shortcuts:true,focusOutline:true});
export function defaultWorkspacePreferences():WorkspacePreferences {return {active:'animation',layouts:Object.fromEntries(workspaceIds.map(id=>[id,workspaceLayout(id)])) as Record<WorkspaceId,DockLayout>,ui:defaultUIPreferences()}}
export function normalizeWorkspacePreferences(value:unknown):WorkspacePreferences {const d=defaultWorkspacePreferences();if(!value||typeof value!=='object')return d;const v=value as Partial<WorkspacePreferences>;if(workspaceIds.includes(v.active as WorkspaceId))d.active=v.active!;for(const id of workspaceIds)if(v.layouts?.[id])d.layouts[id]=normalizeLayout(v.layouts[id]);const u=v.ui;if(u){if(u.scale===90||u.scale===100||u.scale===110)d.ui.scale=u.scale;if(u.density==='compact'||u.density==='comfortable')d.ui.density=u.density;if(typeof u.shortcuts==='boolean')d.ui.shortcuts=u.shortcuts;if(typeof u.focusOutline==='boolean')d.ui.focusOutline=u.focusOutline}return d}
const WORKSPACE_KEY='flush.ui.workspaces.v1';
export function loadWorkspacePreferences():WorkspacePreferences {try{const raw=localStorage.getItem(WORKSPACE_KEY);if(raw)return normalizeWorkspacePreferences(JSON.parse(raw));const d=defaultWorkspacePreferences();const legacy=localStorage.getItem(STORAGE_KEY);if(legacy)d.layouts.animation=normalizeLayout(JSON.parse(legacy));return d}catch{return defaultWorkspacePreferences()}}
export function saveWorkspacePreferences(p:WorkspacePreferences):boolean {try{localStorage.setItem(WORKSPACE_KEY,JSON.stringify(p));return true}catch{return false}}
export type FocusDomain='viewport'|'tools'|'inspector'|'timeline'|'curves'|'outliner'|'assets'|'panel'|'chrome'|'dialog';
export const focusLabels:Record<FocusDomain,string>={viewport:'Lienzo',tools:'Herramientas',inspector:'Inspector',timeline:'Tiempo',curves:'Curvas',outliner:'Jerarquía',assets:'Biblioteca',panel:'Panel',chrome:'Interfaz',dialog:'Diálogo'};
export const toolShortcuts:Record<string,string>={v:'T01',a:'T02',q:'T03',r:'T04',l:'T08',p:'T09',n:'T10',b:'T11',e:'T12',o:'T15',t:'T17',h:'T32',z:'T33'};
export function shortcutAction(key:string,primary:boolean,shift:boolean,alt:boolean,domain:FocusDomain,editable:boolean):string|null {if(editable||domain==='dialog'||alt)return null;const k=key.toLowerCase();if(primary){if(shift)return k==='z'?'redo':k==='f'?'focus':null;return ({n:'new',s:'save',z:'undo',y:'redo'} as Record<string,string>)[k]??null}if(shift)return null;if(domain!=='viewport'&&domain!=='tools')return null;if(k==='0')return 'fit-view';return toolShortcuts[k]?'tool:'+toolShortcuts[k]:null}
