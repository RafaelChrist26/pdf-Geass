import React,{useEffect,useRef,useState} from 'react';
import {invoke} from '@tauri-apps/api/core';
import {commands,names,paletteActions,bind,defaults,lookup,type Action,type Profile} from './preferences';
import {useStrings} from './locale';
export function UtilityBar({profile:p,change,id,page,disabled,work,notice,error}:{profile:Profile;change:(p:Profile)=>void;id?:number;page:number;disabled:boolean;work:(v:boolean)=>void;notice:(s:string)=>void;error:(s:string)=>void}){
 const {t,h}=useStrings(),[op,O]=useState<Action>('import'),dialog=useRef<HTMLDialogElement>(null),archive=useRef<HTMLDialogElement>(null);
 const palette=useRef<HTMLDialogElement>(null), finder=useRef<HTMLDialogElement>(null);
 const [filter,F]=useState(''),[pattern,Q]=useState(''),[folder,G]=useState(false);
 function choose(){F('');palette.current?.showModal()}
 const blocked=(a:Action)=>disabled||(!id&&!['import','batch','folder','verify'].includes(a));
 async function run(a:Action,confirmed=false){
   if(blocked(a))return;if((a==='regex'||a==='folder')&&!confirmed){G(a==='folder');Q('');finder.current?.showModal();return}
   if(a==='archive'&&!confirmed){archive.current?.showModal();return}
   work(true);notice('');error('');try{const result=await (a==='verify'?invoke<string|null>('verify_redaction'):a==='regex'||a==='folder'?invoke<string|null>('search_native',{id:id??null,pattern,folder:a==='folder'}):invoke<string|null>('utility',{id:id??null,page,op:a}));if(result)notice(result)}catch(e){error(String(e))}finally{work(false)}
 }
 useEffect(()=>{const listener=(e:KeyboardEvent)=>{const target=e.target as HTMLElement;if((e.ctrlKey||e.metaKey)&&!e.shiftKey&&!e.altKey&&e.key.toLowerCase()==='k'&&!document.querySelector('dialog[open]')){e.preventDefault();choose();return}const a=lookup(p,e,!!target.closest?.('input,textarea,select,[contenteditable=true],dialog')||!!document.querySelector('dialog[open]'));if(a&&!blocked(a)){e.preventDefault();void run(a)}};window.addEventListener('keydown',listener);return()=>window.removeEventListener('keydown',listener)},[p,id,page,disabled]);
 return <section className="utilitybar" aria-label={t('Utilities')}><label>{t('Utilities')} <select data-id="utility" value={op} onChange={e=>O(e.target.value as Action)}>{commands.map(a=><option key={a} value={a}>{t(names[a])}</option>)}</select></label>
 <button data-id="run-utility" disabled={blocked(op)} title={h(op==='compare'?'Bandingkan raster 144 dpi, bukan makna teks.':op==='batch'?'Proses maksimal 16 PDF. Hasil tiap file dilaporkan.':op==='import'?'Nama baru; PNG 8-bit pada latar putih, ukuran impor 144 dpi.':'Simpan ke nama baru; sumber tidak diubah')} onClick={()=>run(op)}>{t('Run')}</button>
 {p.pins.map(a=><button key={a} data-pin={a} disabled={blocked(a)} onClick={()=>run(a)}>{t(names[a])}</button>)}
 <button onClick={choose} aria-keyshortcuts="Control+K">{t('Commands')} (Ctrl+K)</button>
 <dialog ref={palette} aria-labelledby="palette-title"><h2 id="palette-title">{t('Commands')}</h2>
 <label>{t('Filter commands')} <input autoFocus value={filter} onChange={e=>F(e.target.value)} onKeyDown={e=>{const first=paletteActions(filter,a=>t(names[a])).find(a=>!blocked(a));if(e.key==='Enter'&&first){e.preventDefault();palette.current?.close();void run(first)}}}/></label>
 {paletteActions(filter,a=>t(names[a])).map(a=><button key={a} data-command={a} disabled={blocked(a)} onClick={()=>{palette.current?.close();void run(a)}}>{t(names[a])}</button>)}
 <button onClick={()=>palette.current?.close()}>{t('Close')}</button></dialog>
 <dialog ref={finder} aria-labelledby="regex-title"><form onSubmit={e=>{e.preventDefault();finder.current?.close();void run(folder?'folder':'regex',true)}}><h2 id="regex-title">{t(names[folder?'folder':'regex'])}</h2>
 <label>{t('Pattern')} <input autoFocus required maxLength={256} value={pattern} onChange={e=>Q(e.target.value)}/></label><button>{t('Search')}</button> <button type="button" onClick={()=>finder.current?.close()}>{t('Cancel')}</button></form></dialog>
 <button data-id="prefs" onClick={()=>dialog.current?.showModal()}>{t('Preferences')}</button>
 <dialog ref={archive} aria-label={t('Export PDF/A Candidate')}><p>{h('Simpan kandidat raster PDF/A-1b (144 dpi)? Teks, form, anotasi interaktif, lampiran, dan metadata asli tidak dipertahankan. Hasil ini tidak divalidasi otomatis.')}</p><button autoFocus onClick={()=>archive.current?.close()}>{t('Cancel')}</button><button data-confirm="archive" onClick={()=>{archive.current?.close();void run('archive',true)}}>{t('Export PDF/A Candidate')}</button></dialog>
 <dialog ref={dialog} aria-labelledby="prefs-title"><h2 id="prefs-title">{t('Preferences')}</h2>
 <label>{t('Language')} <select data-pref="lang" value={p.lang} onChange={e=>change({...p,lang:e.target.value as Profile['lang']})}><option value="mixed">English + bantuan Indonesia</option><option value="en">English</option><option value="id">Bahasa Indonesia</option></select></label>
 <label>{t('Theme')} <select data-pref="theme" value={p.theme} onChange={e=>change({...p,theme:e.target.value as Profile['theme']})}>{['light','dark'].map(v=><option key={v} value={v}>{t(v==='light'?'Light':'Dark')}</option>)}</select></label>
 <fieldset><legend>{t('Quick toolbar')} / {t('Shortcut')}</legend>{commands.map(a=><div key={a}><label><input data-toggle={a} type="checkbox" checked={p.pins.includes(a)} onChange={e=>change({...p,pins:e.target.checked?[...p.pins,a]:p.pins.filter(v=>v!==a)})}/>{t(names[a])}</label>
 <select aria-label={t('Shortcut')+' '+t(names[a])} data-shortcut={a} value={p.keys[a]??''} onChange={e=>{try{change(bind(p,a,e.target.value))}catch{error(h('Shortcut sudah digunakan.'))}}}><option value="">{t('None')}</option>{Array.from('123456789',k=><option key={k} value={k} disabled={Object.entries(p.keys).some(([c,v])=>c!==a&&v===k)}>Ctrl+Alt+{k}</option>)}</select></div>)}</fieldset>
 <button onClick={()=>change(defaults)}>{t('Restore defaults')}</button> <button data-id="prefs-close" onClick={()=>dialog.current?.close()}>{t('Close')}</button></dialog></section>
}
