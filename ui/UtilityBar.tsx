import React,{useEffect,useRef,useState} from 'react';
import {invoke} from '@tauri-apps/api/core';
import {commands,names,bind,defaults,lookup,type Action,type Profile} from './preferences';
import {useStrings} from './locale';
export function UtilityBar({profile:p,change,id,page,disabled,work,notice,error}:{profile:Profile;change:(p:Profile)=>void;id?:number;page:number;disabled:boolean;work:(v:boolean)=>void;notice:(s:string)=>void;error:(s:string)=>void}){
 const {t,h}=useStrings(),[op,O]=useState<Action>('import'),dialog=useRef<HTMLDialogElement>(null),archive=useRef<HTMLDialogElement>(null);
 const blocked=(a:Action)=>disabled||(!id&&a!=='import'&&a!=='batch');
 async function run(a:Action,confirmed=false){
   if(blocked(a))return;if(a==='archive'&&!confirmed){archive.current?.showModal();return}
   work(true);notice('');error('');try{const result=await invoke<string|null>('utility',{id:id??null,page,op:a});if(result)notice(result)}catch(e){error(String(e))}finally{work(false)}
 }
 useEffect(()=>{const listener=(e:KeyboardEvent)=>{const target=e.target as HTMLElement;const a=lookup(p,e,!!target.closest?.('input,textarea,select,[contenteditable=true],dialog')||!!document.querySelector('dialog[open]'));if(a&&!blocked(a)){e.preventDefault();void run(a)}};window.addEventListener('keydown',listener);return()=>window.removeEventListener('keydown',listener)},[p,id,page,disabled]);
 return <section className="utilitybar" aria-label={t('Utilities')}><label>{t('Utilities')} <select data-id="utility" value={op} onChange={e=>O(e.target.value as Action)}>{commands.map(a=><option key={a} value={a}>{t(names[a])}</option>)}</select></label>
 <button data-id="run-utility" disabled={blocked(op)} title={h(op==='compare'?'Bandingkan raster 144 dpi, bukan makna teks.':op==='batch'?'Proses maksimal 16 PDF. Hasil tiap file dilaporkan.':op==='import'?'Nama baru; PNG 8-bit pada latar putih, ukuran impor 144 dpi.':'Simpan ke nama baru; sumber tidak diubah')} onClick={()=>run(op)}>{t('Run')}</button>
 {p.pins.map(a=><button key={a} data-pin={a} disabled={blocked(a)} onClick={()=>run(a)}>{t(names[a])}</button>)}
 <button data-id="prefs" onClick={()=>dialog.current?.showModal()}>{t('Preferences')}</button>
 <dialog ref={archive}><p>{h('Simpan kandidat raster PDF/A-1b (144 dpi)? Teks, form, anotasi interaktif, lampiran, dan metadata asli tidak dipertahankan. Hasil ini tidak divalidasi otomatis.')}</p><button autoFocus onClick={()=>archive.current?.close()}>{t('Cancel')}</button><button data-confirm="archive" onClick={()=>{archive.current?.close();void run('archive',true)}}>{t('Export PDF/A Candidate')}</button></dialog>
 <dialog ref={dialog} aria-labelledby="prefs-title"><h2 id="prefs-title">{t('Preferences')}</h2>
 <label>{t('Language')} <select data-pref="lang" value={p.lang} onChange={e=>change({...p,lang:e.target.value as Profile['lang']})}><option value="mixed">English + bantuan Indonesia</option><option value="en">English</option><option value="id">Bahasa Indonesia</option></select></label>
 <label>{t('Theme')} <select data-pref="theme" value={p.theme} onChange={e=>change({...p,theme:e.target.value as Profile['theme']})}>{['light','dark'].map(v=><option key={v} value={v}>{t(v==='light'?'Light':'Dark')}</option>)}</select></label>
 <fieldset><legend>{t('Quick toolbar')} / {t('Shortcut')}</legend>{commands.map(a=><div key={a}><label><input data-toggle={a} type="checkbox" checked={p.pins.includes(a)} onChange={e=>change({...p,pins:e.target.checked?[...p.pins,a]:p.pins.filter(v=>v!==a)})}/>{t(names[a])}</label>
 <select aria-label={t('Shortcut')+' '+t(names[a])} data-shortcut={a} value={p.keys[a]??''} onChange={e=>{try{change(bind(p,a,e.target.value))}catch{error(h('Shortcut sudah digunakan.'))}}}><option value="">{t('None')}</option>{Array.from('123456789',k=><option key={k} value={k} disabled={Object.entries(p.keys).some(([c,v])=>c!==a&&v===k)}>Ctrl+Alt+{k}</option>)}</select></div>)}</fieldset>
 <button onClick={()=>change(defaults)}>{t('Restore defaults')}</button> <button data-id="prefs-close" onClick={()=>dialog.current?.close()}>{t('Close')}</button></dialog></section>
}
