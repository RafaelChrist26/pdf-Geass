import React,{useRef,useState} from 'react';import {invoke} from '@tauri-apps/api/core';import {restoreRecipe,type BatchOp} from './recipe';import {useStrings} from './locale';
const key='ig.batch.recipe.v1';
export function BatchWizard({disabled,work,notice,error}:{disabled:boolean;work:(v:boolean)=>void;notice:(v:string)=>void;error:(s:string)=>void}){
 const {t,h}=useStrings();const dlg=useRef<HTMLDialogElement>(null),[op,O]=useState<BatchOp>('compress'),[confirm,C]=useState(false);
 async function start(){dlg.current?.close();work(true);notice('');error('');try{const r=await invoke<string|null>('utility',{id:null,op:op==='compress'?'batch':'batch-sanitize',page:0});if(r)notice(r)}catch(e){error(String(e))}finally{work(false)}}
 return <section className="utilitybar"><button disabled={disabled} data-batch="wizard" onClick={()=>{O(restoreRecipe(localStorage.getItem(key)));C(false);dlg.current?.showModal()}}>{t('Batch wizard')}</button>
 <dialog ref={dlg} aria-labelledby="recipe-title"><h2 id="recipe-title">{t('Batch wizard')}</h2>{!confirm?<><label>{t('Recipe')} <select data-batch="op" value={op} onChange={e=>O(e.target.value as BatchOp)}><option value="compress">{t('Compress')}</option><option value="sanitize">{t('Remove PDF Metadata')}</option></select></label>
 <button onClick={()=>{localStorage.setItem(key,JSON.stringify({v:1,op}));dlg.current?.close()}}>{t('Save recipe')}</button> <button onClick={()=>C(true)}>{t('Review batch')}</button></>:<>
 <p>{op==='compress'?'.compressed.pdf':'.sanitized.pdf'} · {h('Pilih hingga 16 PDF, lalu folder tujuan. Sumber dan tujuan yang sudah ada tidak ditimpa. Tidak ada file yang diproses otomatis.')}</p>
 {op==='sanitize'&&<p>{h('Bukan redaksi. Isi dokumen dan lampiran tetap ada.')}</p>}<button onClick={start}>{t('Choose files')}</button> <button onClick={()=>C(false)}>{t('Back')}</button></>}
 <button onClick={()=>dlg.current?.close()}>{t('Cancel')}</button></dialog></section>
}
