import {useStrings} from './locale';
import React,{useEffect,useState,useRef} from 'react';
import {invoke} from '@tauri-apps/api/core';
import {visiblePages,thumbnailSize} from './thumbnail';
import {Tile} from './PageView';
const ROW=132;
function Preview({id,page}:{id:number;page:number}){
  const [size,S]=useState<number[]>(),[error,E]=useState('');
  useEffect(()=>{let live=true;const timer=setTimeout(()=>{
    invoke<[number,number]>('page_size',{id,page}).then(s=>{if(live)S(thumbnailSize(...s))}).catch(e=>{if(live)E(String(e))})
  },160);return ()=>{live=false;clearTimeout(timer)}},[id,page]);
  if(error)return <small>{error}</small>;
  if(!size)return null;
  const [w,h]=size;
  return <span style={{position:'relative',width:w,height:h}}><Tile id={id} page={page} rect={[w,h,0,0,w,h]} ratio={1}/></span>
}
export function Thumbnails({id,pages,current,select}:{id:number;pages:number;current:number;select:(p:number)=>void}){
  const {t,h}=useStrings();
  const ref=useRef<HTMLElement>(null),[view,V]=useState([0,0]);
  useEffect(()=>{const el=ref.current!,update=()=>V([el.scrollTop,el.clientHeight]);
    const observer=new ResizeObserver(update);observer.observe(el);el.addEventListener('scroll',update);update();
    return ()=>{observer.disconnect();el.removeEventListener('scroll',update)}},[]);
  useEffect(()=>{const el=ref.current!,y=current*ROW;
    if(y<el.scrollTop||y+ROW>el.scrollTop+el.clientHeight)el.scrollTop=y},[current]);
  return <aside ref={ref} aria-label={t('Thumbnails')}><div style={{position:'relative',height:pages*ROW}}>
    {visiblePages(pages,...view as [number,number],ROW).map(p=><button key={p} aria-label={t('Page')+' '+(p+1)} aria-current={p===current?'page':undefined}
      onClick={()=>select(p)} style={{top:p*ROW}} onKeyDown={e=>{
        const to=e.key==='ArrowDown'?p+1:e.key==='ArrowUp'?p-1:-1;
        if(to>=0&&to<pages){e.preventDefault();select(to);requestAnimationFrame(()=>ref.current?.querySelector<HTMLButtonElement>('[aria-current]')?.focus())}
      }}><Preview id={id} page={p}/><span>{p+1}</span></button>)}</div></aside>
}
