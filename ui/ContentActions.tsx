import React,{useState} from 'react';
import {invoke} from '@tauri-apps/api/core';
import {useStrings} from './locale';
const ops={'edit-block':'Edit simple text block','image-place':'Move / resize image','image-crop':'Clip image (not redaction)','image-replace':'Replace image from PDF',header:'Header',footer:'Footer',watermark:'Text watermark',bates:'Bates numbers',background:'Background color',stamp:'Custom text stamp',calculate:'Calculate field','import-csv':'Import CSV','import-fdf':'Import FDF','fields-csv':'Export CSV','fields-fdf':'Export FDF'} as const;
type Op=keyof typeof ops;
export function ContentActions({id,page,disabled,box,work,notice,error}:{id:number;page:number;disabled:boolean;box:()=>void;work:(v:boolean)=>void;notice:(v:string)=>void;error:(v:string)=>void}){
 const {t,h}=useStrings();const [op,O]=useState<Op>('edit-block'),[pages,P]=useState(''),[original,A]=useState(''),[value,V]=useState(''),[rect,R]=useState(''),[lo,L]=useState(''),[hi,H]=useState('');
 const img=op.startsWith('image-'),calc=op==='calculate',data=op.includes('csv')||op.includes('fdf');
 async function save(){
   const selection=pages.trim()?pages.split(',').map(x=>Number(x.trim())):[page+1];
   const r=op==='image-place'||op==='image-crop'?rect.split(',').map(Number):null;
   if(!selection.every(n=>Number.isSafeInteger(n)&&n>0)||(r&&(r.length!==4||!r.every(Number.isFinite)))||[lo,hi].some(v=>calc&&v!==''&&!Number.isSafeInteger(Number(v)))){error('Periksa nomor halaman, batas atau koordinat.');return}
   work(true);notice('');error('');try{
     const path=op.startsWith('fields-')?await invoke<string|null>('utility',{id,page,op}):await invoke<string|null>('page_copy',{id,edit:{op,pages:selection,rect:r,content:{original,value,min:calc&&lo!==''?Number(lo):null,max:calc&&hi!==''?Number(hi):null}}});
     if(path)notice(path)
   }catch(e){error(String(e))}finally{work(false)}
 }
 return <fieldset disabled={disabled}><legend>{t('Content and form data')}</legend><label>{t('Operation')}<select data-content="op" value={op} onChange={e=>O(e.target.value as Op)}>{(Object.keys(ops) as Op[]).map(k=><option key={k} value={k}>{t(ops[k])}</option>)}</select></label>
 {!data&&!calc&&<label>{t('Page numbers')}<input placeholder={String(page+1)} value={pages} onChange={e=>P(e.target.value)}/></label>}
 {(op==='edit-block'||calc)&&<label>{t(calc?'Field name':'Exact original block')}<input data-content="original" value={original} onChange={e=>A(e.target.value)}/></label>}
 {!img&&!data&&<label>{t(calc?'Integer expression':op==='background'?'Color (RRGGBB)':'Text')}<input data-content="value" value={value} onChange={e=>V(e.target.value)} placeholder={calc?'Units * Rate':undefined}/></label>}
 {calc&&<><label>{t('Minimum')}<input type="number" value={lo} onChange={e=>L(e.target.value)}/></label><label>{t('Maximum')}<input type="number" value={hi} onChange={e=>H(e.target.value)}/></label></>}
 {(op==='image-place'||op==='image-crop')&&<label>{t('Rectangle (points)')}<input data-content="rect" placeholder="left,bottom,right,top" value={rect} onChange={e=>R(e.target.value)}/></label>}
 {op==='image-replace'&&<p>{h('Pilih PDF satu halaman dengan satu gambar RGB/gray sederhana.')}</p>}
 {op==='edit-block'&&<><p>{h('Hanya blok teks sederhana. Kotak teks adalah anotasi terpisah; bukan pengganti atau redaksi.')}</p><button onClick={box}>{t('Add Text Box')}</button></>}
 <button data-content="save" onClick={save}>{t('Save new copy')}</button></fieldset>
}
