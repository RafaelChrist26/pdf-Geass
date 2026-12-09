export const tools=['Browse','Highlight','Underline','StrikeOut','Text','FreeText','Line','Polygon','Square','Circle','Ink'] as const;
export type Tool=typeof tools[number];
export type Point=[number,number];
export type Geometry=[Point,Point,Point];
export type Mark={kind:Exclude<Tool,'Browse'>;id:string;page:number;points:Point[];text:string};
export type History={current:Mark[];past:Mark[][];future:Mark[][];checkpoint:Mark[]};
export function initial():History{const current:Mark[]=[];return {current,past:[],future:[],checkpoint:current}}
export function append(h:History,group:Mark[]):History{return group.length?{...h,past:[...h.past.slice(-127),h.current],future:[],current:[...h.current,...group]}:h}
export function undo(h:History):History{const current=h.past.at(-1);return current?{...h,past:h.past.slice(0,-1),future:[h.current,...h.future],current}:h}
export function redo(h:History):History{const current=h.future[0];return current?{...h,past:[...h.past,h.current],future:h.future.slice(1),current}:h}
export function saved(h:History):History{return {...h,checkpoint:h.current}}
export function dirty(h:History){return h.current!==h.checkpoint}
export function unproject([o,u,v]:Geometry,[a,b]:Point):Point{return [o[0]+a*(u[0]-o[0])+b*(v[0]-o[0]),o[1]+a*(u[1]-o[1])+b*(v[1]-o[1])]}
export function project([o,u,v]:Geometry,[x,y]:Point):Point{
 const a=u[0]-o[0],b=u[1]-o[1],c=v[0]-o[0],d=v[1]-o[1],det=a*d-b*c;
 return [((x-o[0])*d-(y-o[1])*c)/det,((y-o[1])*a-(x-o[0])*b)/det];
}
