import {useStrings} from './locale';
import React,{useState,useEffect} from 'react';
import {invoke} from '@tauri-apps/api/core';
export function PageActions({id,page,disabled,work,notice,error}:{id:number;page:number;disabled:boolean;work:(b:boolean)=>void;notice:(s:string)=>void;error:(s:string)=>void}){
  const {t,h}=useStrings();
 const [name,N]=useState(''),[index,I]=useState(1);
 const [op,O]=useState('extract'),[list,L]=useState(''),[degrees,D]=useState(90),[rect,R]=useState('');
 useEffect(()=>{const on=(e:Event)=>O((e as CustomEvent<string>).detail);window.addEventListener('ig-pageop',on);return ()=>window.removeEventListener('ig-pageop',on)},[]);
 const nav=op.startsWith('bookmark-')||op==='page-label'||op.startsWith('layer-')||op.startsWith('comment-');
 async function save(){
   const field=list.trim()||String(page+1);
   const pages=op==='merge'||op==='compress'?[]:field.split(',').map(v=>Number(v.trim()));
   if(pages.some(v=>!Number.isSafeInteger(v)||v<1)){error('Gunakan nomor halaman mulai 1, dipisah koma.');return}
   const box=op==='crop'?rect.split(',').map(Number):null;
   if(box&&(box.length!==4||box.some(v=>!Number.isFinite(v)))){error('CropBox memerlukan empat angka.');return}
   work(true);notice('');error('');
   try{const path=await invoke<string|null>('page_copy',{id,edit:{op,pages,entry:nav?{name,index}:null,degrees:op==='rotate'?degrees:null,rect:box}});
     if(path)notice('Salinan halaman tersimpan: '+path)
   }catch(e){error(String(e))}finally{work(false)}
 }
 return <fieldset disabled={disabled}><legend>{t('Pages')}</legend><select aria-label={t('Page operation')} value={op} onChange={e=>O(e.target.value)}>
 {['extract','delete','reorder','rotate','crop','merge','split','compress','bookmark-add','bookmark-edit','bookmark-delete','page-label','layer-on','layer-off','comment-reply','comment-status'].map(k=><option key={k} value={k}>{t(k[0].toUpperCase()+k.slice(1))}</option>)}</select>
 {op==='compress'&&<p>{h('Kompresi lossless seluruh dokumen. Jika tidak lebih kecil, tidak ada file baru.')}</p>}{op!=='merge'&&op!=='compress'&&<label>{t(op==='split'?'Split after page':'Page numbers')}<input aria-label={t('Page numbers')} title={h('Nomor mulai 1; kosong memakai halaman aktif')} placeholder={String(page+1)} value={list} onChange={e=>L(e.target.value)}/></label>}
 {nav&&op!=='bookmark-delete'&&!op.startsWith('layer-')&&<label>{t(op==='comment-reply'?'Reply':op==='comment-status'?'Review state':'Title or prefix')}<input maxLength={256} value={name} onChange={e=>N(e.target.value)}/></label>}
 {(op==='bookmark-delete'||op==='bookmark-edit'||op.startsWith('layer-')||op.startsWith('comment-'))&&<label>{t('Index (starts at 1)')}<input type="number" min={1} value={index} onChange={e=>I(+e.target.value)}/></label>}
 {op==='rotate'&&<select aria-label={t('Rotation')} value={degrees} onChange={e=>D(+e.target.value)}>{[90,180,270].map(v=><option key={v}>{v}</option>)}</select>}
 {op==='crop'&&<label>{t('CropBox')}<input aria-label={t('CropBox')} placeholder="left,bottom,right,top" title={h('Koordinat PDF dalam poin; crop bukan redaksi')} value={rect} onChange={e=>R(e.target.value)}/></label>}
 <button aria-label={t('Save Page Copy')} onClick={save} title={h('Simpan ke nama baru; sumber tidak diubah')}>{t('Save Page Copy')}</button></fieldset>
}
