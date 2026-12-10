import React,{useRef} from 'react';
import {commands,names,bind,defaults,type Profile} from './preferences';
import {useStrings} from './locale';
import {useCommands} from './commands';
import {Icon} from './icons';
export function Preferences({profile:p,change,error}:{profile:Profile;change:(p:Profile)=>void;error:(s:string)=>void}){
 const {t,h}=useStrings(),dialog=useRef<HTMLDialogElement>(null);
 useCommands({prefs:()=>{if(!document.querySelector('dialog[open]'))dialog.current?.showModal()}});
 return <>
 <button className="big" data-id="prefs" onClick={()=>dialog.current?.showModal()}><Icon n="gear"/><span>{t('Preferences')}</span></button>
 <dialog ref={dialog} aria-labelledby="prefs-title"><h2 id="prefs-title">{t('Preferences')}</h2>
 <label>{t('Language')} <select data-pref="lang" value={p.lang} onChange={e=>change({...p,lang:e.target.value as Profile['lang']})}><option value="mixed">English + bantuan Indonesia</option><option value="en">English</option><option value="id">Bahasa Indonesia</option></select></label>
 <label>{t('Theme')} <select data-pref="theme" value={p.theme} onChange={e=>change({...p,theme:e.target.value as Profile['theme']})}>{['light','dark'].map(v=><option key={v} value={v}>{t(v==='light'?'Light':'Dark')}</option>)}</select></label>
 <fieldset><legend>{t('Quick toolbar')} / {t('Shortcut')}</legend>{commands.map(a=><div key={a}><label><input data-toggle={a} type="checkbox" checked={p.pins.includes(a)} onChange={e=>change({...p,pins:e.target.checked?[...p.pins,a]:p.pins.filter(v=>v!==a)})}/>{t(names[a])}</label>
 <select aria-label={t('Shortcut')+' '+t(names[a])} data-shortcut={a} value={p.keys[a]??''} onChange={e=>{try{change(bind(p,a,e.target.value))}catch{error(h('Shortcut sudah digunakan.'))}}}><option value="">{t('None')}</option>{Array.from('123456789',k=><option key={k} value={k} disabled={Object.entries(p.keys).some(([c,v])=>c!==a&&v===k)}>Ctrl+Alt+{k}</option>)}</select></div>)}</fieldset>
 <button onClick={()=>change(defaults)}>{t('Restore defaults')}</button> <button data-id="prefs-close" onClick={()=>dialog.current?.close()}>{t('Close')}</button></dialog>
 </>
}
