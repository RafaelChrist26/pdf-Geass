import {useStrings,Locale} from './locale';
import {restore,type Profile} from './preferences';
import {UtilityBar} from './UtilityBar';
import React, {useState,useEffect,useCallback} from 'react';
import {createRoot} from 'react-dom/client';
import {invoke} from '@tauri-apps/api/core';
import {PageView,clearTiles} from './PageView';
import './style.css';
import {type Zoom,stepZoom} from './zoom';
import {SearchBar,type Hit} from './SearchBar';
import {Thumbnails} from './Thumbnails';
import {tools,initial,append,undo,redo,saved,dirty,type Tool,type Mark} from './history';
import {FormActions} from './FormActions';
import {BatchWizard} from './BatchWizard';
import {InfoPanel} from './InfoPanel';
import {ContentActions} from './ContentActions';
import {PageActions} from './PageActions';
import {PrivacyPanel,type Mask} from './PrivacyPanel';
type Doc = {id:number; pages:number; name:string; ocr:boolean};
function Viewer({profile,change}:{profile:Profile;change:(p:Profile)=>void}) {
  const {t,h}=useStrings();
  const [doc,setDoc]=useState<Doc|null>(null), [error,setError]=useState(''), [busy,setBusy]=useState(false);
  const [page,P]=useState(0),[hit,H]=useState<Hit|null>(null);
  const select=useCallback((h:Hit|null)=>{H(h);if(h)P(h.page)},[]);
  const [hist,history]=useState(initial),[tool,T]=useState<Tool>('Browse'),[text,content]=useState(''),[notice,N]=useState('');
  const [masks,M]=useState<Mask[]>([]),[password,pw]=useState('');const passDialog=React.useRef<HTMLDialogElement>(null);
  function add(group:Mark[]){if(hist.current.length+group.length>2048){setError('Batas 2048 anotasi per sesi.');return}history(h=>append(h,group));setError('');N('')}
  async function save(){
    if(!doc||busy||masks.length||!hist.current.length)return;
    setBusy(true);setError('');N('');
    try{if(await invoke<boolean>('save_copy',{id:doc.id,marks:hist.current})){history(saved);N('Salinan tersimpan')}}catch(e){setError(String(e))}finally{setBusy(false)}
  }
  const [zoom,Z]=useState<Zoom>(1);
  useEffect(()=>{const key=(e:KeyboardEvent)=>{
    if(!(e.ctrlKey||e.metaKey)||e.altKey||document.querySelector('dialog[open]'))return;
    if(e.key==='s'){e.preventDefault();void save()}
    if(e.key.toLowerCase()==='z'&&!busy && !(e.target instanceof HTMLInputElement||e.target instanceof HTMLTextAreaElement)){e.preventDefault();history(e.shiftKey?redo:undo);N('')}
    if(e.key==='o'){e.preventDefault();if(!busy)void open()}
    if(['+','=','-','0'].includes(e.key)){e.preventDefault();Z(z=>e.key==='0'?1:stepZoom(z,e.key==='-'?-1:1))}
  };window.addEventListener('keydown',key);return ()=>window.removeEventListener('keydown',key)},[busy,doc,hist,masks]);
  async function open(password?:string) {
    if((dirty(hist)||masks.length>0)&&!window.confirm(h('Buang perubahan anotasi yang belum disimpan?')))return;
    setBusy(true); setError('');
    try { const next=await invoke<Doc|null>('open_pdf',{password:password??null}); if(next){clearTiles();P(0);H(null);setDoc(next);M([]);history(initial());N('');content('');T('Browse')} }
    catch(e){setError(String(e))} finally{setBusy(false)}
  }
  return <><header><strong>Immergreen PDF</strong> <button data-cmd="open" disabled={busy} onClick={()=>open()} title={h('Buka PDF lokal')}>{t('Open')}</button><button disabled={busy} onClick={()=>passDialog.current?.showModal()}>{t('Open with Password')}</button><dialog ref={passDialog} aria-label={t('Open with Password')} onClose={()=>pw('')}><form onSubmit={e=>{e.preventDefault();passDialog.current?.close();void open(password)}}><label>{t('Password')}<input type="password" autoComplete="off" value={password} onChange={e=>pw(e.target.value)}/></label><button type="button" onClick={()=>passDialog.current?.close()}>{t('Cancel')}</button><button disabled={!password}>{t('Choose PDF')}</button></form></dialog>
    <button aria-label={t('Zoom out')} title={h('Perkecil')} disabled={!doc} onClick={()=>Z(z=>stepZoom(z,-1))}>−</button>
    <select data-id="zoom" aria-label={t('Zoom')} disabled={!doc} value={zoom} onChange={e=>Z(e.target.value==='page'||e.target.value==='width'?e.target.value:Number(e.target.value))}>
      {[.25,.5,.75,1,1.25,1.5,2,3,4].map(z=><option key={z} value={z}>{100*z}%</option>)}<option value="width">{t('Fit width')}</option><option value="page">{t('Fit page')}</option></select>
    <button aria-label={t('Zoom in')} title={h('Perbesar')} disabled={!doc} onClick={()=>Z(z=>stepZoom(z,1))}>+</button>{doc && <SearchBar key={doc.id} {...doc} select={select}/>}<InfoPanel id={doc?.id} disabled={busy} error={setError}/></header><BatchWizard disabled={busy||hist.current.length>0||!!masks.length} work={setBusy} notice={N} error={setError}/><UtilityBar profile={profile} change={change} id={doc?.id} page={page} disabled={busy||hist.current.length>0||!!masks.length} work={setBusy} notice={N} error={setError}/>
    {doc&&<nav aria-label={t('Annotations')}><label>{t('Tool')} <select aria-label={t('Annotation tool')} disabled={busy||!!masks.length} value={tool} onChange={e=>T(e.target.value as Tool)}>{tools.map(k=><option value={k} key={k}>{t(k==='Text'?'Sticky note':k==='FreeText'?'Text box':k==='Ink'?'Pencil':k)}</option>)}</select></label>
    <button aria-label={t('Undo')} title={h('Urungkan anotasi')} disabled={busy||!hist.past.length} onClick={()=>{history(undo);N('')}}>{t('Undo')}</button>
    <button aria-label={t('Redo')} title={h('Ulangi anotasi')} disabled={busy||!hist.future.length} onClick={()=>{history(redo);N('')}}>{t('Redo')}</button>
    <button aria-label={t('Save Annotated Copy')} title={h('Tulis revisi ke file baru; sumber tidak ditimpa')} disabled={busy||!!masks.length||!dirty(hist)||!hist.current.length} onClick={save}>{t('Save Annotated Copy')}</button></nav>}
    <main>{doc && <Thumbnails key={doc.id} {...doc} current={page} select={P}/>} {doc ? <PageView key={doc.id+':'+page} id={doc.id} page={page} zoom={zoom} masks={masks} edit={{tool:masks.length?'Browse':tool,marks:hist.current,text,busy,add,error:setError}} hit={hit?.page===page?hit:null}/> : h('Pilih Open untuk membaca PDF.')}{doc&&<section className="props" aria-label={t('Properties')}><b>{t('Properties')}</b><PrivacyPanel key={doc.id} ocr={doc.ocr} id={doc.id} page={page} masks={masks} M={M} disabled={busy||hist.current.length>0} work={setBusy} notice={N} error={setError}/><FormActions id={doc.id} page={page} disabled={busy||!!masks.length||hist.current.length>0} work={setBusy} notice={N} error={setError}/><ContentActions id={doc.id} page={page} disabled={busy||!!masks.length||hist.current.length>0} box={()=>T('FreeText')} work={setBusy} notice={N} error={setError}/><PageActions id={doc.id} page={page} disabled={busy||!!masks.length||hist.current.length>0} work={setBusy} notice={N} error={setError}/>{hist.current.length>0&&<p>{h('Buka salinan beranotasi untuk mengolah halamannya.')}</p>}<p>{h(tool==='Polygon'?'Klik titik, lalu Enter untuk selesai.':tool==='Browse'?'Pilih alat untuk menambah anotasi.':'Tarik pada halaman untuk menandai area.')}</p>{(tool==='Text'||tool==='FreeText')&&<label>{t('Text')}<textarea aria-label={t('Annotation text')} maxLength={4096} value={text} onChange={e=>content(e.target.value)} /></label>}{tool!=='Browse'&&<p>{h('Keyboard: panah menggeser, Shift memperbesar langkah, Spasi memilih titik, Enter selesai, Esc batal.')}</p>}<b>{t('Comments')}</b><ol>{hist.current.slice(-100).map(m=><li key={m.id}><button onClick={()=>P(m.page)} title={h('Ke halaman anotasi')}>{m.kind} · {m.page+1}</button> {m.text}</li>)}</ol></section>}</main>
    <footer role="status">{h(error) || h(notice) || (dirty(hist)?h('Belum disimpan · '):'')+(busy ? h('Membuka…') : doc ? doc.name+' · '+(page+1)+' / '+doc.pages : t('Ready'))}</footer></>;
}
function App(){
  const [profile,change]=useState(()=>restore(localStorage.getItem('ig.preferences.v1')));
  useEffect(()=>{document.documentElement.dataset.theme=profile.theme;document.documentElement.lang=profile.lang==='id'?'id':'en';localStorage.setItem('ig.preferences.v1',JSON.stringify(profile))},[profile]);
  return <Locale.Provider value={profile.lang}><Viewer profile={profile} change={change}/></Locale.Provider>
}
createRoot(document.getElementById('root')!).render(<App/>);
