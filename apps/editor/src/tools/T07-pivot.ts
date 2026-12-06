import type {GeometryRow,Vec2} from '../../../../packages/contracts/src/generated.ts';
export function worldPivot(row:GeometryRow):Vec2{const [a,b,c,d,x,y]=row.matrix;const p=row.pivot??{x:0,y:0};return {x:a*p.x+c*p.y+x,y:b*p.x+d*p.y+y};}
