import {useStrings} from './locale';
import React,{useState,useRef} from 'react';
import {invoke} from '@tauri-apps/api/core';
export type Mask={page:number;rect:number[]};
export function PrivacyPanel({id,page,ocr,disabled,masks,M,work,notice,error}:{id:number;ocr:boolean;page:number;disabled:boolean;masks:Mask[];M:(m:Mask[])=>void;work:(b:boolean)=>void;notice:(s:string)=>void;error:(s:string)=>void}){
  const {t,h}=useStrings();
 const [lang,L]=useState('eng');
 const [box,B]=useState('10,10,60,40'),[pw,P]=useState('');const dialog=useRef<HTMLDialogElement>(null);
 function mark(){const a=box.split(',').map(v=>v.trim()===''?NaN:Number(v)/100);
   if(a.length!==4||!a.every(v=>Number.isFinite(v)&&v>=0&&v<=1)||a[2]<=a[0]||a[3]<=a[1]||masks.length>=1024){error('Masukkan kiri,atas,kanan,bawah dalam persen tampilan halaman.');return}
   error('');M([...masks,{page,rect:a}])
 }
 async function exportCopy(op:'redact'|'encrypt'|'sanitize'|'ocr'){
   work(true);notice('');error('');
   try{const path=op==='ocr'?await invoke<string|null>('ocr_copy',{id,lang}):op==='redact'?await invoke<string|null>('redact_copy',{id,masks}):await invoke<string|null>('page_copy',{id,edit:{op,pages:[],password:op==='encrypt'?pw:null}});
     if(path)notice((op==='ocr'?'Salinan OCR tersimpan: ':op==='redact'?'Salinan redaksi tersimpan: ':op==='encrypt'?'Salinan terenkripsi tersimpan: ':'Salinan tanpa Info/XMP tersimpan: ')+path)
   }catch(e){error(String(e))}finally{work(false);P('')}
 }
 return <fieldset disabled={disabled}><legend>{t('Privacy & OCR')}</legend>{ocr?<><label>{t('OCR language')}<select aria-label={t('OCR language')} value={lang} onChange={e=>L(e.target.value)}><option value="eng">{t('English')}</option><option value="ind">{t('Indonesian')}</option></select></label><button disabled={!!masks.length} aria-label={t('Save Searchable Copy')} title={h('Kenali halaman scan secara lokal. Halaman dengan teks dilewati. Ini bukan redaksi.')} onClick={()=>exportCopy('ocr')}>{t('Save Searchable Copy')}</button></>:<p>{h('OCR tidak tersedia di platform ini.')}</p>}<label>{t('Mask (%)')}<input data-field="mask" value={box} onChange={e=>B(e.target.value)} title={h('Kiri, atas, kanan, bawah dalam persen halaman tampak')}/></label>
 <button aria-label={t('Mark redaction')} onClick={mark}>{t('Mark redaction')}</button>
 <button disabled={!masks.length} onClick={()=>M([])}>{t('Clear marks')}</button>
 <button disabled={!masks.length} aria-label={t('Export Redacted Copy')} onClick={()=>dialog.current?.showModal()}>{t('Export Redacted Copy')}</button>
 <dialog ref={dialog} aria-labelledby="redact-title"><h2 id="redact-title">{t('Confirm redaction')}</h2><p>{h('Periksa area hitam sebelum mengekspor.')} {masks.length} {h('area pada halaman')} {[...new Set(masks.map(m=>m.page+1))].join(', ')}. {h('Hanya area tersebut disensor. Semua halaman menjadi gambar; teks, field, lampiran, metadata dan revisi lama tidak disalin. File asli tetap ada.')}</p>
 <button autoFocus onClick={()=>dialog.current?.close()}>{t('Cancel')}</button><button aria-label={t('Confirm Redaction')} onClick={()=>{dialog.current?.close();void exportCopy('redact')}}>{t('Export image-only copy')}</button></dialog>
 <label>{t('New password')}<input data-field="password" type="password" autoComplete="new-password" value={pw} onChange={e=>P(e.target.value)}/></label>
 <button disabled={!pw||!!masks.length} onClick={()=>exportCopy('encrypt')}>{t('Encrypt Copy')}</button>
 <button data-field="metadata" disabled={!!masks.length} title={h('Hapus Info, XMP dokumen/objek dan revisi lama. Bukan redaksi isi, EXIF, komentar atau lampiran.')} onClick={()=>exportCopy('sanitize')}>{t('Remove PDF Metadata')}</button></fieldset>
}
