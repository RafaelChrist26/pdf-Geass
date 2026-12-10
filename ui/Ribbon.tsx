import React,{useState} from 'react';
import {useStrings} from './locale';
export type TabId='file'|'home'|'view'|'comment'|'protect'|'form'|'organize'|'convert';
export const tabs:{id:TabId;label:string}[]=[{id:'file',label:'File'},{id:'home',label:'Home'},{id:'view',label:'View'},{id:'comment',label:'Comment'},{id:'protect',label:'Protect'},{id:'form',label:'Form'},{id:'organize',label:'Organize'},{id:'convert',label:'Convert'}];
// Every pane stays mounted so dialogs, wizard state and masks survive tab changes.
// Inactive panes use visibility (not display) so a dialog opened by a shortcut still renders.
export function Ribbon({panes,start='home'}:{panes:Record<TabId,React.ReactNode>;start?:TabId}){
 const {t}=useStrings(),[tab,T]=useState<TabId>(start);
 function move(e:React.KeyboardEvent,i:number){
  const to=e.key==='ArrowRight'?i+1:e.key==='ArrowLeft'?i-1:e.key==='Home'?0:e.key==='End'?tabs.length-1:-1;
  if(to<0)return;e.preventDefault();e.stopPropagation();const n=tabs[(to+tabs.length)%tabs.length].id;T(n);requestAnimationFrame(()=>document.getElementById('tab-'+n)?.focus())
 }
 return <div className="ribbon">
  <div role="tablist" aria-label={t('Ribbon')}>{tabs.map((x,i)=><button key={x.id} role="tab" id={'tab-'+x.id} aria-selected={tab===x.id} aria-controls={'pane-'+x.id} tabIndex={tab===x.id?0:-1} onClick={()=>T(x.id)} onKeyDown={e=>move(e,i)}>{t(x.label)}</button>)}</div>
  {tabs.map(x=><div key={x.id} role="tabpanel" id={'pane-'+x.id} aria-labelledby={'tab-'+x.id} className="pane" data-inactive={tab===x.id?undefined:''}>{panes[x.id]}</div>)}
 </div>
}
export function Group({name,children}:{name:string;children:React.ReactNode}){
 const {t}=useStrings();return <div className="group" role="group" aria-label={t(name)}><div className="tools">{children}</div><span className="gname" aria-hidden="true">{t(name)}</span></div>
}
