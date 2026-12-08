import type {Color,Appearance,Command,Id,Vec2} from '../../../../packages/contracts/src/generated.ts';
export type PenAnchor={position:Vec2;incoming:Vec2;outgoing:Vec2};
export type PenOptions={smooth:boolean;fill:boolean;stroke:boolean;fillColor?:Color;strokeColor?:Color};
export const defaultPenOptions:PenOptions={smooth:true,fill:true,stroke:true};
export const MAX_ANCHORS=1024;
const valid=(p:Vec2)=>Number.isFinite(p.x)&&Number.isFinite(p.y)&&Math.abs(p.x)<=1e9&&Math.abs(p.y)<=1e9;
export function penAnchor(position:Vec2,drag:Vec2,smooth:boolean):PenAnchor|null{
 if(!valid(position)||!valid(drag))return null;
 const outgoing={...drag},incoming=smooth?{x:2*position.x-drag.x,y:2*position.y-drag.y}:{...position};
 return valid(incoming)?{position:{...position},incoming,outgoing}:null;
}
export function appendAnchor(anchors:PenAnchor[],a:PenAnchor):PenAnchor[]{if(anchors.length>=MAX_ANCHORS||!valid(a.position)||!valid(a.incoming)||!valid(a.outgoing)||anchors.some(p=>p.position.x===a.position.x&&p.position.y===a.position.y))return anchors;return [...anchors,a];}
export function closeTarget(anchors:PenAnchor[],point:Vec2,tolerance:number):boolean{return anchors.length>=3&&Number.isFinite(tolerance)&&tolerance>0&&Math.hypot(anchors[0].position.x-point.x,anchors[0].position.y-point.y)<=tolerance;}
const xy=(p:Vec2)=>`${p.x} ${p.y}`;
export function penPath(anchors:PenAnchor[],closed=false):string{if(!anchors.length)return '';let d=`M ${xy(anchors[0].position)}`;for(let i=1;i<anchors.length;i++)d+=` C ${xy(anchors[i-1].outgoing)} ${xy(anchors[i].incoming)} ${xy(anchors[i].position)}`;if(closed&&anchors.length>=3)d+=` C ${xy(anchors[anchors.length-1].outgoing)} ${xy(anchors[0].incoming)} ${xy(anchors[0].position)} Z`;return d;}
export function penCommand(composition:Id,layer:Id,anchors:PenAnchor[],closed:boolean,opts:PenOptions):Command|null{
 if(anchors.length<(closed?3:2)||anchors.length>MAX_ANCHORS||anchors.some(a=>![a.position,a.incoming,a.outgoing].every(valid)))return null;
 const fill=closed&&opts.fill,stroke=opts.stroke;if(!fill&&!stroke)return null;
 const appearance:Appearance={fill:fill?{Solid:{...(opts.fillColor??{r:1,g:.79,b:.16,a:1})}}:'None',stroke:{paint:stroke?{Solid:{...(opts.strokeColor??{r:.16,g:.14,b:.09,a:1})}}:'None',width:stroke?2:0,cap:'Butt',join:'Miter'},opacity:1,blend_mode:'Normal',visible:true};
 return {id:'VEC-001',composition,layer,anchors,closed,appearance};
}
