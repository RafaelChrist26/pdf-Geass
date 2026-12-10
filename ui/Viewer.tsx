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
import {Preferences} from './PreferencesDialog';
import {Ribbon,Group} from './Ribbon';
import {Icon,type IconName} from './icons';
import {matchCommand,emit,pageOp,formOp,useCommands,shortcutOf,type Cmd} from './commands';
const toolIcon:Record<string,IconName>={Highlight:'highlight',Underline:'underline',StrikeOut:'strike',Text:'note',FreeText:'textbox',Line:'line',Square:'square',Circle:'circle',Polygon:'polygon',Ink:'pencil',Browse:'hand'};
const toolLabel=(k:string)=>k==='Text'?'Sticky note':k==='FreeText'?'Text box':k==='Ink'?'Pencil':k;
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
  const [left,setLeft]=useState(true),[right,setRight]=useState(true),[goto,G]=useState('');
  const pageInput=React.useRef<HTMLInputElement>(null),last=doc?doc.pages-1:0,go=(p:number)=>{if(doc)P(Math.max(0,Math.min(last,p)))};
  useEffect(()=>{G(doc?String(page+1):'')},[doc,page]);
  useEffect(()=>{const key=(e:KeyboardEvent)=>{
    if(document.querySelector('dialog[open]'))return;
    const el=e.target as HTMLElement,editing=el instanceof HTMLInputElement||el instanceof HTMLTextAreaElement||el instanceof HTMLSelectElement||!!el.isContentEditable;
    const cmd=matchCommand(e,editing);if(!cmd)return;e.preventDefault();emit(cmd)
  };window.addEventListener('keydown',key);return ()=>window.removeEventListener('keydown',key)},[]);
  useCommands({open:()=>{if(!busy)void open()},save:()=>void save(),
    undo:()=>{if(!busy){history(undo);N('')}},redo:()=>{if(!busy){history(redo);N('')}},
    zoomIn:()=>Z(z=>stepZoom(z,1)),zoomOut:()=>Z(z=>stepZoom(z,-1)),actualSize:()=>Z(1),fitWidth:()=>Z('width'),fitPage:()=>Z('page'),
    firstPage:()=>go(0),lastPage:()=>go(last),nextPage:()=>go(page+1),prevPage:()=>go(page-1),
    goToPage:()=>{pageInput.current?.focus();pageInput.current?.select()},
    thumbnails:()=>setLeft(v=>!v),properties:()=>setRight(v=>!v),
    comments:()=>{setRight(true);requestAnimationFrame(()=>document.getElementById('comments')?.scrollIntoView({block:'nearest'}))},
    closeDoc:()=>close()});
  function close(){
    if(!doc||busy)return;
    if((dirty(hist)||masks.length>0)&&!window.confirm(h('Buang perubahan anotasi yang belum disimpan?')))return;
    clearTiles();setDoc(null);P(0);H(null);M([]);history(initial());N('');setError('');content('');T('Browse')
  }
  function reveal(section:string,field?:string){setRight(true);requestAnimationFrame(()=>{const el=document.querySelector<HTMLElement>('[data-section='+section+']');el?.scrollIntoView({block:'nearest'});(field?el?.querySelector<HTMLElement>('[data-field='+field+']'):el?.querySelector<HTMLElement>('select,input,button,textarea'))?.focus()})}
  const idle=busy||!doc,locked=busy||!!masks.length;
  const big=(icon:IconName,label:string,run:()=>void,o:{cmd?:Cmd;off?:boolean;tip?:string;op?:string;form?:string;protect?:string}={})=>
    <button className="big" data-pageop={o.op} data-formop={o.form} data-protect={o.protect} disabled={o.off} title={o.tip?h(o.tip):o.cmd&&shortcutOf(o.cmd)||undefined} aria-keyshortcuts={o.cmd?shortcutOf(o.cmd).replace(/\+/g,'+'):undefined} onClick={run}><Icon n={icon}/><span>{t(label)}</span></button>;
  const later=(icon:IconName,label:string)=>big(icon,label,()=>{},{off:true,tip:'Belum tersedia.'});
  async function open(password?:string) {
    if((dirty(hist)||masks.length>0)&&!window.confirm(h('Buang perubahan anotasi yang belum disimpan?')))return;
    setBusy(true); setError('');
    try { const next=await invoke<Doc|null>('open_pdf',{password:password??null}); if(next){clearTiles();P(0);H(null);setDoc(next);M([]);history(initial());N('');content('');T('Browse')} }
    catch(e){setError(String(e))} finally{setBusy(false)}
  }
  const ribbon={
    file:<><Group name="Open">{big('open','Open',()=>emit('open'),{cmd:'open',off:busy})}<button className="big" disabled={busy} onClick={()=>passDialog.current?.showModal()}><Icon n="key"/><span>{t('Open with Password')}</span></button>
      <dialog ref={passDialog} aria-label={t('Open with Password')} onClose={()=>pw('')}><form onSubmit={e=>{e.preventDefault();passDialog.current?.close();void open(password)}}><label>{t('Password')}<input type="password" autoComplete="off" value={password} onChange={e=>pw(e.target.value)}/></label><button type="button" onClick={()=>passDialog.current?.close()}>{t('Cancel')}</button><button disabled={!password}>{t('Choose PDF')}</button></form></dialog>
      {big('close','Close',()=>emit('closeDoc'),{cmd:'closeDoc',off:idle})}</Group>
      <Group name="Application"><Preferences profile={profile} change={change} error={setError}/><InfoPanel id={doc?.id} disabled={busy} error={setError}/></Group>
      <Group name="Batch"><BatchWizard disabled={busy||hist.current.length>0||!!masks.length} work={setBusy} notice={N} error={setError}/></Group>
      <Group name="Output">{later('print','Print')}{later('mail','Email')}</Group></>,
    home:<><Group name="Tools">{big('hand','Hand tool',()=>T('Browse'),{off:idle||locked,tip:'Kembali ke mode jelajah.'})}</Group>
      <Group name="Panes">{big('thumbs','Thumbnails',()=>emit('thumbnails'),{cmd:'thumbnails'})}{big('panel','Properties',()=>emit('properties'),{cmd:'properties'})}{big('comment','Comments',()=>emit('comments'),{cmd:'comments',off:idle})}</Group></>,
    view:<><Group name="Zoom">{big('zoomIn','Zoom in',()=>emit('zoomIn'),{cmd:'zoomIn',off:idle})}{big('zoomOut','Zoom out',()=>emit('zoomOut'),{cmd:'zoomOut',off:idle})}{big('actual','Actual size',()=>emit('actualSize'),{cmd:'actualSize',off:idle})}{big('fitWidth','Fit width',()=>emit('fitWidth'),{cmd:'fitWidth',off:idle})}{big('fitPage','Fit page',()=>emit('fitPage'),{cmd:'fitPage',off:idle})}</Group>
      <Group name="Navigate">{big('first','First page',()=>emit('firstPage'),{cmd:'firstPage',off:idle})}{big('prev','Previous page',()=>emit('prevPage'),{cmd:'prevPage',off:idle})}{big('next','Next page',()=>emit('nextPage'),{cmd:'nextPage',off:idle})}{big('last','Last page',()=>emit('lastPage'),{cmd:'lastPage',off:idle})}</Group>
      <Group name="Find">{big('search','Find',()=>emit('find'),{cmd:'find',off:idle})}</Group></>,
    comment:<><Group name="Markup">{tools.filter(k=>k!=='Browse').map(k=><button key={k} className="big" data-tool={k} aria-pressed={tool===k} disabled={idle||locked} onClick={()=>T(k)}><Icon n={toolIcon[k]}/><span>{t(toolLabel(k))}</span></button>)}</Group>
      <Group name="Tool list"><label className="field">{t('Tool')} <select aria-label={t('Annotation tool')} disabled={idle||locked} value={tool} onChange={e=>T(e.target.value as Tool)}>{tools.map(k=><option value={k} key={k}>{t(toolLabel(k))}</option>)}</select></label></Group>
      <Group name="Review">{big('comment','Comments',()=>emit('comments'),{cmd:'comments',off:idle})}</Group></>,
    protect:<Group name="Privacy">{big('shield','Mark redaction',()=>reveal('privacy','mask'),{off:idle,protect:'mask',tip:'Menandai area saja; ekspor memerlukan konfirmasi di panel kanan.'})}{big('key','Encrypt Copy',()=>reveal('privacy','password'),{off:idle,protect:'password'})}{big('check','Remove PDF Metadata',()=>reveal('privacy','metadata'),{off:idle,protect:'metadata'})}{big('shield','Privacy & OCR',()=>reveal('privacy'),{off:idle})}</Group>,
    form:<Group name="Forms">{([['create','form','Create'],['fill','edit','Fill'],['flatten','stack','Flatten all fields']] as [string,IconName,string][]).map(([op,icon,label])=>big(icon,label,()=>{formOp(op);reveal('forms')},{off:idle||locked||hist.current.length>0,form:op}))}</Group>,
    organize:<><Group name="Pages">{([['extract','pages'],['delete','close'],['reorder','convert'],['rotate','redo'],['crop','fitPage'],['merge','stack'],['split','layers']] as [string,IconName][]).map(([op,icon])=>big(icon,op[0].toUpperCase()+op.slice(1),()=>{pageOp(op);reveal('pages')},{off:idle||locked||hist.current.length>0,op}))}</Group>
      <Group name="Navigation">{([['bookmark-add','bookmark','Add bookmark'],['bookmark-edit','edit','Edit bookmark'],['bookmark-delete','close','Delete bookmark'],['page-label','info','Page label'],['layer-on','layers','Layer on'],['layer-off','layers','Layer off']] as [string,IconName,string][]).map(([op,icon,label])=>big(icon,label,()=>{pageOp(op);reveal('pages')},{off:idle||locked||hist.current.length>0,op}))}</Group><Group name="Content">{big('edit','Content and form data',()=>reveal('content'),{off:idle})}</Group></>,
    convert:<UtilityBar profile={profile} id={doc?.id} page={page} disabled={busy||hist.current.length>0||!!masks.length} work={setBusy} notice={N} error={setError}/>
  };
  return <><header className="titlebar"><span className="brand"><Icon n="logo"/><strong>pdf-Geass</strong></span>
    <div className="quick" role="toolbar" aria-label={t('Quick access')}>
    <button data-cmd="open" aria-label={t('Open')} disabled={busy} onClick={()=>open()} title={h('Buka PDF lokal')+' · '+shortcutOf('open')}><Icon n="open"/></button>
    <button aria-label={t('Save Annotated Copy')} title={h('Tulis revisi ke file baru; sumber tidak ditimpa')+' · '+shortcutOf('save')} disabled={busy||!!masks.length||!dirty(hist)||!hist.current.length||!doc} onClick={save}><Icon n="save"/></button>
    <button aria-label={t('Undo')} title={h('Urungkan anotasi')+' · '+shortcutOf('undo')} disabled={busy||!doc||!hist.past.length} onClick={()=>{history(undo);N('')}}><Icon n="undo"/></button>
    <button aria-label={t('Redo')} title={h('Ulangi anotasi')+' · '+shortcutOf('redo')} disabled={busy||!doc||!hist.future.length} onClick={()=>{history(redo);N('')}}><Icon n="redo"/></button></div>
    {doc && <SearchBar key={doc.id} {...doc} select={select}/>}</header>
    <Ribbon panes={ribbon}/>
    <main>{doc && left && <div className="leftpane"><div className="panetabs" role="tablist" aria-label={t('Navigation panes')}><button role="tab" aria-selected="true" aria-controls="leftbody">{t('Thumbnails')}</button><button role="tab" aria-selected="false" disabled title={h('Daftar belum ada; ubah lewat Organize.')}>{t('Bookmarks')}</button><button role="tab" aria-selected="false" disabled title={h('Daftar belum ada; ubah lewat Organize.')}>{t('Layers')}</button></div><div id="leftbody"><Thumbnails key={doc.id} {...doc} current={page} select={P}/></div></div>} {doc ? <PageView key={doc.id+':'+page} id={doc.id} page={page} zoom={zoom} masks={masks} edit={{tool:masks.length?'Browse':tool,marks:hist.current,text,busy,add,error:setError}} hit={hit?.page===page?hit:null}/> : h('Pilih Open untuk membaca PDF.')}{doc&&right&&<section className="props" aria-label={t('Properties')}><b>{t('Properties')}</b><div data-section="privacy"><PrivacyPanel key={doc.id} ocr={doc.ocr} id={doc.id} page={page} masks={masks} M={M} disabled={busy||hist.current.length>0} work={setBusy} notice={N} error={setError}/></div><div data-section="forms"><FormActions id={doc.id} page={page} disabled={busy||!!masks.length||hist.current.length>0} work={setBusy} notice={N} error={setError}/></div><div data-section="content"><ContentActions id={doc.id} page={page} disabled={busy||!!masks.length||hist.current.length>0} box={()=>T('FreeText')} work={setBusy} notice={N} error={setError}/></div><div data-section="pages"><PageActions id={doc.id} page={page} disabled={busy||!!masks.length||hist.current.length>0} work={setBusy} notice={N} error={setError}/>{hist.current.length>0&&<p>{h('Buka salinan beranotasi untuk mengolah halamannya.')}</p>}</div><p>{h(tool==='Polygon'?'Klik titik, lalu Enter untuk selesai.':tool==='Browse'?'Pilih alat untuk menambah anotasi.':'Tarik pada halaman untuk menandai area.')}</p>{(tool==='Text'||tool==='FreeText')&&<label>{t('Text')}<textarea aria-label={t('Annotation text')} maxLength={4096} value={text} onChange={e=>content(e.target.value)} /></label>}{tool!=='Browse'&&<p>{h('Keyboard: panah menggeser, Shift memperbesar langkah, Spasi memilih titik, Enter selesai, Esc batal.')}</p>}<b id="comments">{t('Comments')}</b><ol>{hist.current.slice(-100).map(m=><li key={m.id}><button onClick={()=>P(m.page)} title={h('Ke halaman anotasi')}>{m.kind} · {m.page+1}</button> {m.text}</li>)}</ol></section>}</main>
    <nav className="lowerbar" aria-label={t('Page and zoom')}>
      <div className="pagenav"><button aria-label={t('First page')} title={shortcutOf('firstPage')} disabled={idle||page===0} onClick={()=>emit('firstPage')}><Icon n="first"/></button>
        <button aria-label={t('Previous page')} title={shortcutOf('prevPage')} disabled={idle||page===0} onClick={()=>emit('prevPage')}><Icon n="prev"/></button>
        <input ref={pageInput} inputMode="numeric" aria-label={t('Go to page')} title={shortcutOf('goToPage')} disabled={idle} value={goto} onChange={e=>G(e.target.value.replace(/\D/g,''))} onBlur={()=>G(doc?String(page+1):'')} onKeyDown={e=>{if(e.key==='Enter'){e.preventDefault();if(goto)go(Number(goto)-1);(e.target as HTMLElement).blur()}}}/>
        <span aria-hidden="true">/ {doc?doc.pages:0}</span>
        <button aria-label={t('Next page')} title={shortcutOf('nextPage')} disabled={idle||page>=last} onClick={()=>emit('nextPage')}><Icon n="next"/></button>
        <button aria-label={t('Last page')} title={shortcutOf('lastPage')} disabled={idle||page>=last} onClick={()=>emit('lastPage')}><Icon n="last"/></button></div>
      <div className="zoombar"><button aria-label={t('Zoom out')} title={h('Perkecil')+' · '+shortcutOf('zoomOut')} disabled={!doc} onClick={()=>emit('zoomOut')}><Icon n="zoomOut"/></button>
        <select data-id="zoom" aria-label={t('Zoom')} disabled={!doc} value={zoom} onChange={e=>Z(e.target.value==='page'||e.target.value==='width'?e.target.value:Number(e.target.value))}>
          {[.25,.5,.75,1,1.25,1.5,2,3,4].map(z=><option key={z} value={z}>{100*z}%</option>)}<option value="width">{t('Fit width')}</option><option value="page">{t('Fit page')}</option></select>
        <button aria-label={t('Zoom in')} title={h('Perbesar')+' · '+shortcutOf('zoomIn')} disabled={!doc} onClick={()=>emit('zoomIn')}><Icon n="zoomIn"/></button></div></nav>
    <footer role="status">{h(error) || h(notice) || (dirty(hist)?h('Belum disimpan · '):'')+(busy ? h('Membuka…') : doc ? doc.name+' · '+(page+1)+' / '+doc.pages : t('Ready'))}</footer></>;
}
function App(){
  const [profile,change]=useState(()=>restore(localStorage.getItem('ig.preferences.v1')));
  useEffect(()=>{document.documentElement.dataset.theme=profile.theme;document.documentElement.lang=profile.lang==='id'?'id':'en';localStorage.setItem('ig.preferences.v1',JSON.stringify(profile))},[profile]);
  return <Locale.Provider value={profile.lang}><Viewer profile={profile} change={change}/></Locale.Provider>
}
createRoot(document.getElementById('root')!).render(<App/>);
