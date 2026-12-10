import React,{useEffect,useRef,useState} from 'react';
import {invoke} from '@tauri-apps/api/core';
import {unproject,project,type Geometry,type Point,type Mark,type Tool} from './history';
export type EditState={tool:Tool;marks:Mark[];text:string;busy:boolean;add:(m:Mark[])=>void;error:(message:string)=>void};
function region(a:Point,b:Point){return {x:Math.min(a[0],b[0]),y:Math.min(a[1],b[1]),width:Math.abs(a[0]-b[0]),height:Math.abs(a[1]-b[1])}}
function preview(kind:Tool,pts:Point[],text:string){
 if(pts.length===0)return null;
 const a=pts[0],b=pts.at(-1)!,r=region(a,b), poly=pts.map(p=>p.join(',')).join(' ');
 switch(kind){
 case 'Circle':return <ellipse cx={r.x+r.width/2} cy={r.y+r.height/2} rx={r.width/2} ry={r.height/2}/>;
 case 'Line':case 'Ink':return <polyline points={poly}/>;
 case 'Polygon':return <polygon points={poly}/>;
 case 'Highlight':case 'Underline':case 'StrikeOut':
   return pts.filter((_,i)=>i%2===0).map((p,i)=>{const rect=region(p,pts[2*i+1]??p);return kind==='Highlight'?<rect key={i} {...rect} fill="#12845d" opacity=".5"/>:
     <line key={i} x1={rect.x} x2={rect.x+rect.width} y1={rect.y+rect.height*(kind==='StrikeOut'?.5:1)} y2={rect.y+rect.height*(kind==='StrikeOut'?.5:1)}/>});
 case 'Text':return <rect {...r} fill="#187859"><title>{text}</title></rect>;
 case 'FreeText':return <><rect {...r} strokeDasharray="3 2"/><text x={r.x+3} y={r.y+Math.min(r.height,24)} stroke="none" fill="#086749" fontSize={Math.min(22,r.height)}>{text}</text></>;
 default:return <rect {...r}/>;
 }
}
export function AnnotationSurface({id,page,edit}:{id:number;page:number;edit:EditState}){
 const [geom,G]=useState<Geometry|null>(null),[path,P]=useState<Point[]>([]);
 const [cursor,C]=useState<Point|null>(null);
 const ref=useRef<SVGSVGElement>(null),drag=useRef<Point[]>([]),version=useRef(0);
 const set=(p:Point[])=>{drag.current=p;P(p)};
 useEffect(()=>{let live=true;invoke<Geometry>('page_geometry',{id,page}).then(g=>{if(live)G(g)}).catch(e=>{if(live)edit.error(String(e))});return ()=>{live=false}},[id,page]);
 useEffect(()=>{set([]);C(null);const v=++version.current;return ()=>{if(version.current===v)version.current++}},[id,page,edit.tool,edit.busy]);
 const point=(e:React.PointerEvent):Point=>{const r=ref.current!.getBoundingClientRect();
   return [Math.max(0,Math.min(1,(e.clientX-r.left)/r.width)),Math.max(0,Math.min(1,(e.clientY-r.top)/r.height))]};
 async function finish(raw:Point[]){
   const kind=edit.tool;set([]);if(!geom||kind==='Browse'||edit.busy)return;
   const generation=version.current;
   let points=raw.map(p=>unproject(geom,p));
   try{
     if(kind==='Text'){const [x,y]=points[0];points=[[x,y],[x+18,y-18]]}
     else if(kind==='Highlight'||kind==='Underline'||kind==='StrikeOut'){
       const boxes=await invoke<number[][]>('selection',{id,page,ends:[...points[0],...points.at(-1)!]});
       if(generation!==version.current)return;
       if(!boxes.length)throw Error('Mulai dan akhiri seleksi pada teks asli.');
       points=boxes.flatMap(([x,y,u,v])=>[[x,y],[u,v]] as Point[])
     }else if(kind==='Polygon' && points.length<3)throw Error('Poligon perlu tiga titik.');
     else if(points.length<2)throw Error('Tarik untuk menentukan ukuran anotasi.');
     if((kind==='Text'||kind==='FreeText')&&!edit.text.trim())throw Error('Isi teks di panel Properties.');
     edit.add([{kind,page,id:crypto.randomUUID(),points,text:kind==='Text'||kind==='FreeText'?edit.text:''}]);
   }catch(e){edit.error(String(e))}
 }
 const svg=(p:Point):Point=>[p[0]*1000,p[1]*1000],active=!!geom && !edit.busy && edit.tool!=='Browse';
 return <svg ref={ref} viewBox="0 0 1000 1000" preserveAspectRatio="none" tabIndex={active?0:-1} aria-label="Annotation surface" data-editable={active}
   style={{position:'absolute',inset:0,width:'100%',height:'100%',touchAction:active?'none':'auto',pointerEvents:active?'auto':'none',cursor:active?'crosshair':undefined}}
   onPointerDown={e=>{if(!active||e.button!==0)return;e.currentTarget.focus({preventScroll:true});
     if(e.nativeEvent.isTrusted)e.currentTarget.setPointerCapture(e.pointerId);
     const p=point(e);set(edit.tool==='Polygon'?[...drag.current,p]:[p])}}
   onPointerMove={e=>{if(!active||!drag.current.length||edit.tool==='Polygon')return;const p=point(e);set(edit.tool==='Ink'?[...drag.current.slice(0,8191),p]:[drag.current[0],p])}}
   onPointerCancel={()=>set([])}
   onPointerUp={e=>{if(!drag.current.length||edit.tool==='Polygon')return;const p=point(e);void finish(edit.tool==='Ink'?[...drag.current,p]:[drag.current[0],p])}}
   onFocus={()=>C(p=>p??[.5,.5])} onBlur={()=>C(null)}
   onKeyDown={e=>{
     if(!active)return;
     const here:Point=cursor??[.5,.5],step=e.shiftKey?.05:.005;
     const dirs:Record<string,Point>={ArrowLeft:[-step,0],ArrowRight:[step,0],ArrowUp:[0,-step],ArrowDown:[0,step]};
     if(e.key==='Escape'){set([]);return}
     if(dirs[e.key]){
       e.preventDefault();const [dx,dy]=dirs[e.key],p:Point=[Math.max(0,Math.min(1,here[0]+dx)),Math.max(0,Math.min(1,here[1]+dy))];C(p);
       if(drag.current.length && edit.tool!=='Polygon')set(edit.tool==='Ink'?[...drag.current.slice(0,8191),p]:[drag.current[0],p]);
     }else if(e.key===' '){
       e.preventDefault();set(edit.tool==='Polygon'?[...drag.current,here]:[here]);
     }else if(e.key==='Enter'){
       e.preventDefault();if(edit.tool==='Polygon')void finish(drag.current);
       else if(edit.tool==='Text'||drag.current.length)void finish(edit.tool==='Ink'?drag.current:[drag.current[0]??here,here]);
       else set([here]);
     }
   }}
   onDoubleClick={()=>{if(edit.tool==='Polygon')void finish(drag.current)}}>
    {geom && edit.marks.filter(m=>m.page===page).map(m=><g key={m.id} data-annotation={m.kind}>{preview(m.kind,m.points.map(p=>svg(project(geom,p))),m.text)}</g>)}
    {active&&cursor&&<path d={`M${1000*cursor[0]-7} ${1000*cursor[1]}h14 M${1000*cursor[0]} ${1000*cursor[1]-7}v14`} stroke="#214a40" vectorEffect="non-scaling-stroke" fill="none"/>}
    <g opacity=".55">{preview(edit.tool,path.map(svg),edit.text)}</g>
 </svg>;
}
