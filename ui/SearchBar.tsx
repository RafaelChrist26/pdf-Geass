import {useStrings} from './locale';
import React,{useState,useEffect,useRef} from 'react';
import {invoke} from '@tauri-apps/api/core';
export type Hit={page:number;rects:number[][]};
export function SearchBar({id,pages,select}:{id:number;pages:number;select:(h:Hit|null)=>void}){
  const {t,h}=useStrings();
  const [query,Q]=useState(''),[hits,H]=useState<Hit[]>([]),[index,I]=useState(0),[status,S]=useState('');
  const input=useRef<HTMLInputElement>(null);
  useEffect(()=>{const onKey=(e:KeyboardEvent)=>{if((e.ctrlKey||e.metaKey)&&e.key==='f'){e.preventDefault();input.current?.focus()}};
    window.addEventListener('keydown',onKey);return ()=>window.removeEventListener('keydown',onKey)},[]);
  useEffect(()=>{let live=true;H([]);I(0);select(null);S('');
    const timer=setTimeout(async()=>{if(!query)return;S('Searching…');const result:Hit[]=[];
      try{for(let page=0;page<pages;page++){
        const rects=await invoke<number[][][]>('find_text',{id,page,query});
        if(!live)return;for(const r of rects)result.push({page,rects:r});
        if(result.length>20000)throw Error('Terlalu banyak hasil; persempit pencarian.');
      }H(result);select(result[0]??null);S(result.length?'':'0 hits')}
      catch(e){if(live)S(String(e))}
    },160);return ()=>{live=false;clearTimeout(timer)}
  },[id,pages,query,select]);
  const step=(d:number)=>{if(!hits.length)return;const i=(index+d+hits.length)%hits.length;I(i);select(hits[i])};
  return <section aria-label={t('Search')}><input data-id="find" aria-label={t('Find text')} ref={input} value={query} maxLength={256} placeholder={t('Find text')} title={h('Cari teks asli di semua halaman')} onChange={e=>Q(e.target.value)} onKeyDown={e=>{if(e.key==='Enter')step(e.shiftKey?-1:1)}}/>
    <button aria-label={t('Previous result')} disabled={!hits.length} onClick={()=>step(-1)}>↑</button><button aria-label={t('Next result')} disabled={!hits.length} onClick={()=>step(1)}>↓</button>
    <output>{hits.length?`${index+1}/${hits.length}`:t(status)}</output></section>
}
