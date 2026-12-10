import React,{useState,useRef} from 'react';import {invoke} from '@tauri-apps/api/core';import {useStrings} from './locale';
type Notices={files:Record<string,string>;texts:Record<string,string>};
export function InfoPanel({id,disabled,error}:{id?:number;disabled:boolean;error:(s:string)=>void}){
 const {t,h}=useStrings(),dlg=useRef<HTMLDialogElement>(null),[data,D]=useState<Notices>(),[item,I]=useState(''),[result,R]=useState<Record<string,boolean|number>|null>(null);
 async function about(){R(null);try{const n:Notices=JSON.parse(await invoke<string>('offline_notices'));D(n);I(Object.keys(n.files)[0]);dlg.current?.showModal()}catch(e){error(String(e))}}
 async function check(){try{R(await invoke('pdf_accessibility',{id}));dlg.current?.showModal()}catch(e){error(String(e))}}
 return <><button data-info="about" onClick={about}>{t('About')}</button><button data-info="access" disabled={!id||disabled} onClick={check}>{t('Check PDF accessibility')}</button>
 <dialog ref={dlg} aria-labelledby="info-title"><h2 id="info-title">{result?t('PDF structure check'):t('About')+' · Immergreen PDF'}</h2>
 {result?<><p>{h('Pemeriksaan struktur dasar, bukan pengesahan PDF/UA atau jaminan urutan baca.')}</p><dl>{Object.entries(result).map(([k,v])=><React.Fragment key={k}><dt>{k}</dt><dd>{String(v)}</dd></React.Fragment>)}</dl></>:data&&<>
 <p>Apache-2.0 · {t('Offline notices')}</p><label>{t('License file')} <select value={item} onChange={e=>I(e.target.value)}>{Object.keys(data.files).map(k=><option key={k}>{k}</option>)}</select></label><pre tabIndex={0}>{data.texts[data.files[item]]}</pre></>}
 <button onClick={()=>dlg.current?.close()}>{t('Close')}</button></dialog></>
}
