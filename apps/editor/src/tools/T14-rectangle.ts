import type {Color,Appearance,Command,Id} from '../../../../packages/contracts/src/generated.ts';
export type Point={x:number;y:number};
export type RectangleOptions={radius:number;ratio:boolean;fill:boolean;stroke:boolean;fillColor?:Color;strokeColor?:Color};
export const defaultRectangleOptions:RectangleOptions={radius:0,ratio:false,fill:true,stroke:true};
export type RectangleDraft={origin:Point;width:number;height:number;radius:number;appearance:Appearance};
export function rectangleDraft(start:Point,end:Point,options:RectangleOptions,shift=false):RectangleDraft|null{
 if(![start.x,start.y,end.x,end.y,options.radius].every(Number.isFinite)||options.radius<0)return null;
 let dx=end.x-start.x,dy=end.y-start.y;if(options.ratio||shift){const size=Math.max(Math.abs(dx),Math.abs(dy));dx=(dx<0?-1:1)*size;dy=(dy<0?-1:1)*size;}
 if(Math.abs(dx)<1||Math.abs(dy)<1||Math.abs(dx)>1e9||Math.abs(dy)>1e9||(!options.fill&&!options.stroke))return null;
 const appearance:Appearance={fill:options.fill?{Solid:{...(options.fillColor??{r:1,g:.79,b:.16,a:1})}}:'None',stroke:{paint:options.stroke?{Solid:{...(options.strokeColor??{r:.16,g:.14,b:.09,a:1})}}:'None',width:options.stroke?2:0,cap:'Butt',join:'Miter'},opacity:1,blend_mode:'Normal',visible:true};
 return {origin:{x:Math.min(start.x,start.x+dx),y:Math.min(start.y,start.y+dy)},width:Math.abs(dx),height:Math.abs(dy),radius:options.radius,appearance};
}
export function rectangleCommand(composition:Id,layer:Id,d:RectangleDraft):Command{return {id:'VEC-003',composition,layer,origin:d.origin,width:d.width,height:d.height,radii:[d.radius,d.radius,d.radius,d.radius],appearance:d.appearance};}
