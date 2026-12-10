import {useStrings} from './locale';
import React,{useState,useEffect} from 'react';
import {invoke} from '@tauri-apps/api/core';
export function FormActions({id,page,disabled,work,notice,error}:{id:number;page:number;disabled:boolean;work:(b:boolean)=>void;notice:(s:string)=>void;error:(s:string)=>void}){
  const {t,h}=useStrings();
 const [op,O]=useState('create'),[kind,K]=useState('text'),[name,N]=useState(''),[value,V]=useState(''),[choices,C]=useState(''),[rect,R]=useState('20,20,160,45');
 useEffect(()=>{const on=(e:Event)=>O((e as CustomEvent<string>).detail);window.addEventListener('ig-formop',on);return ()=>window.removeEventListener('ig-formop',on)},[]);
 async function save(){
   const box=op==='create'?rect.split(',').map(Number):null;
   if(box&&(box.length!==4||box.some(v=>!Number.isFinite(v)))){error('Rect memerlukan empat angka dalam poin PDF.');return}
   const form=op==='flatten'?null:{kind,name,value,choices:choices.split(',').map(v=>v.trim()).filter(Boolean)};
   work(true);error('');notice('');
   try{const path=await invoke<string|null>('page_copy',{id,edit:{op,pages:op==='create'?[page+1]:[],rect:box,form}});
     if(path)notice('Salinan form tersimpan: '+path)
   }catch(e){error(String(e))}finally{work(false)}
 }
 return <fieldset disabled={disabled}><legend>{t('Forms')}</legend><select aria-label={t('Form operation')} value={op} onChange={e=>O(e.target.value)}>
 <option value="create">{t('Create')}</option><option value="fill">{t('Fill')}</option><option value="flatten">{t('Flatten all fields')}</option></select>
 {op==='create'&&<><select aria-label={t('Field type')} value={kind} onChange={e=>K(e.target.value)}>{['text','checkbox','radio','dropdown'].map(k=><option key={k} value={k}>{t(k)}</option>)}</select>
 <label>{t('Widget rect')}<input value={rect} onChange={e=>R(e.target.value)} title={h('Koordinat left,bottom,right,top pada halaman aktif')}/></label>
 {(kind==='radio'||kind==='dropdown')&&<label>{t('Choices')}<input value={choices} onChange={e=>C(e.target.value)} title={h('Pilihan unik dipisah koma')}/></label>}</>}
 {op!=='flatten'&&<><label>{t('Field name')}<input aria-label={t('Field name')} value={name} onChange={e=>N(e.target.value)}/></label>
 <label>{t('Field value')}<input aria-label={t('Field value')} title={h('Checkbox: Yes atau Off; radio/dropdown: salah satu pilihan')} value={value} onChange={e=>V(e.target.value)}/></label></>}
 <button aria-label={t('Save Form Copy')} onClick={save} title={h('Simpan form ke nama baru')}>{t('Save Form Copy')}</button></fieldset>
}
