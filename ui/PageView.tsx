import React,{useEffect,useRef,useState} from 'react';
import {invoke} from '@tauri-apps/api/core';

import {scaleFor,type Zoom} from './zoom';
import type {Hit} from './SearchBar';
import {AnnotationSurface,type EditState} from './AnnotationSurface';
import type {Mask} from './PrivacyPanel';
const TILE=512, LIMIT=32*1024*1024;
const cache=new Map<string,ArrayBuffer>(); let bytes=0;
export function clearTiles(){cache.clear();bytes=0}
export function Tile({id,page,rect,ratio}:{id:number;page:number;rect:number[];ratio:number}){
  const ref=useRef<HTMLCanvasElement>(null), [err,error]=useState('');
  const key=[id,page,...rect].join(':');
  useEffect(()=>{
    let live=true;
    (async()=>{
      let data=cache.get(key);
      if(!data) data=await invoke<ArrayBuffer>('tile',{id,page,rect});
      if(!live) return;
      if(cache.delete(key)) bytes-=data.byteLength;
      cache.set(key,data);bytes+=data.byteLength;
      while(bytes>LIMIT){const k=cache.keys().next().value!;bytes-=cache.get(k)!.byteLength;cache.delete(k)}
      const c=ref.current!;
      c.getContext('2d')!.putImageData(new ImageData(new Uint8ClampedArray(data),rect[4],rect[5]),0,0);
      c.dataset.ready=key;
    })().catch(e=>{if(live) error(String(e))});
    return ()=>{live=false};
  },[key]);
  return err?<span role="alert">{err}</span>:<canvas ref={ref} width={rect[4]} height={rect[5]} style={{position:'absolute',left:rect[2]/ratio,top:rect[3]/ratio,width:rect[4]/ratio,height:rect[5]/ratio}}/>;
}

export function PageView({id,page,zoom,hit,edit,masks}:{id:number;page:number;zoom:Zoom;hit:Hit|null;edit:EditState;masks:Mask[]}){
  const pane=useRef<HTMLDivElement>(null);
  const [size,S]=useState<number[]>([]),[err,E]=useState(''),[view,V]=useState([0,0,1,1]);
  useEffect(()=>{let live=true;invoke<number[]>('page_size',{id,page}).then(s=>{if(live)S(s)}).catch(e=>{if(live)E(String(e))});return ()=>{live=false}},[id,page]);
  useEffect(()=>{const p=pane.current!;const update=()=>V([p.scrollLeft,p.scrollTop,p.clientWidth,p.clientHeight]);
    const ro=new ResizeObserver(update);ro.observe(p);p.addEventListener('scroll',update);update();
    return ()=>{ro.disconnect();p.removeEventListener('scroll',update)}},[]);
  const ratio=window.devicePixelRatio||1;
  const scale=Math.min(scaleFor(zoom,size[0],size[1],view[2],view[3]),32768/(ratio*Math.max(...size)));
  const fw=Math.max(1,Math.min(32768,Math.round(size[0]*scale*ratio))),fh=Math.max(1,Math.min(32768,Math.round(size[1]*scale*ratio)));
  useEffect(()=>{if(hit && size.length)pane.current?.querySelector('mark')?.scrollIntoView({block:'nearest',inline:'nearest'})},[hit,size,fw,fh]);
  const tiles=[];
  if(size.length) for(let y=Math.floor(view[1]*ratio/TILE)*TILE;y<Math.min(fh,(view[1]+view[3])*ratio);y+=TILE)
    for(let x=Math.floor(view[0]*ratio/TILE)*TILE;x<Math.min(fw,(view[0]+view[2])*ratio);x+=TILE){
      const rect=[fw,fh,x,y,Math.min(TILE,fw-x),Math.min(TILE,fh-y)];
      tiles.push(<Tile key={rect.join(':')} {...{id,page,rect,ratio}}/>)
    }
  return <div className="viewport" ref={pane} aria-label="PDF page" tabIndex={0}>{err || (!!size.length && <div className="paper" style={{width:fw/ratio,height:fh/ratio}}>{tiles}{hit?.rects.map(([l,t,r,b],i)=><mark key={i} style={{position:'absolute',left:l*fw/ratio,top:t*fh/ratio,width:(r-l)*fw/ratio,height:(b-t)*fh/ratio,background:'#ffbd0090',pointerEvents:'none'}}/>)}<AnnotationSurface id={id} page={page} edit={edit}/>{masks.filter(m=>m.page===page).map(({rect:[l,t,r,b]},i)=><div data-redaction key={i} aria-label="Redaction preview" style={{position:'absolute',background:'#000',pointerEvents:'none',left:l*fw/ratio,top:t*fh/ratio,width:(r-l)*fw/ratio,height:(b-t)*fh/ratio}}/>)}</div>)}</div>
}
