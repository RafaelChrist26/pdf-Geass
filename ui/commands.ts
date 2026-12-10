import {useEffect,useRef} from 'react';
export type Cmd='open'|'save'|'undo'|'redo'|'find'|'zoomIn'|'zoomOut'|'actualSize'|'fitWidth'|'fitPage'|'firstPage'|'lastPage'|'nextPage'|'prevPage'|'goToPage'|'nextHit'|'prevHit'|'prefs'|'palette'|'thumbnails'|'comments'|'properties'|'closeDoc';
export type Chord={key?:string;code?:string;ctrl?:boolean;shift?:boolean;alt?:boolean};
type KeyLike=Pick<KeyboardEvent,'key'|'code'|'ctrlKey'|'metaKey'|'shiftKey'|'altKey'>;
// Shortcuts follow the public manual cited in docs/shortcuts.md.
// The command palette is not in the manual and takes Ctrl+Shift+P because Ctrl+K is Preferences there.
export const keymap:{cmd:Cmd;chords:Chord[];editable?:boolean}[]=[
 {cmd:'open',chords:[{key:'o',ctrl:true}],editable:true},
 {cmd:'save',chords:[{key:'s',ctrl:true}],editable:true},
 {cmd:'undo',chords:[{key:'z',ctrl:true}]},
 {cmd:'redo',chords:[{key:'y',ctrl:true},{key:'z',ctrl:true,shift:true}]},
 {cmd:'find',chords:[{key:'f',ctrl:true},{key:'f',ctrl:true,alt:true}],editable:true},
 {cmd:'nextHit',chords:[{key:'F3'}]},
 {cmd:'prevHit',chords:[{key:'F3',shift:true}]},
 {cmd:'zoomIn',chords:[{code:'NumpadAdd',ctrl:true},{key:'=',ctrl:true},{key:'+',ctrl:true,shift:true}],editable:true},
 {cmd:'zoomOut',chords:[{code:'NumpadSubtract',ctrl:true},{key:'-',ctrl:true}],editable:true},
 {cmd:'actualSize',chords:[{key:'1',ctrl:true}],editable:true},
 {cmd:'fitWidth',chords:[{key:'2',ctrl:true}],editable:true},
 {cmd:'fitPage',chords:[{key:'0',ctrl:true}],editable:true},
 {cmd:'firstPage',chords:[{key:'Home'}]},
 {cmd:'lastPage',chords:[{key:'End'}]},
 {cmd:'nextPage',chords:[{key:'ArrowRight',ctrl:true}]},
 {cmd:'prevPage',chords:[{key:'ArrowLeft',ctrl:true}]},
 {cmd:'goToPage',chords:[{key:'n',ctrl:true,shift:true}],editable:true},
 {cmd:'prefs',chords:[{key:'k',ctrl:true}],editable:true},
 {cmd:'palette',chords:[{key:'p',ctrl:true,shift:true}],editable:true},
 {cmd:'thumbnails',chords:[{key:'t',ctrl:true}],editable:true},
 {cmd:'comments',chords:[{key:'m',ctrl:true}],editable:true},
 {cmd:'properties',chords:[{key:'`',ctrl:true}],editable:true},
 {cmd:'closeDoc',chords:[{key:'w',ctrl:true}],editable:true},
];
const same=(c:Chord,e:KeyLike)=>(c.key?e.key.toLowerCase()===c.key.toLowerCase():true)&&(c.code?e.code===c.code:true)
 &&(e.ctrlKey||e.metaKey)===!!c.ctrl&&e.shiftKey===!!c.shift&&e.altKey===!!c.alt;
export function matchCommand(e:KeyLike,editing:boolean):Cmd|null{
 for(const k of keymap)if((!editing||k.editable)&&k.chords.some(c=>same(c,e)))return k.cmd;
 return null
}
export function label(c:Chord){
 const key=c.code==='NumpadAdd'?'Num+':c.code==='NumpadSubtract'?'Num-':c.key==='ArrowRight'?'Right':c.key==='ArrowLeft'?'Left':(c.key??'').length===1?(c.key as string).toUpperCase():c.key;
 return [c.ctrl&&'Ctrl',c.alt&&'Alt',c.shift&&'Shift',key].filter(Boolean).join('+')
}
export const shortcutOf=(cmd:Cmd)=>{const k=keymap.find(k=>k.cmd===cmd);return k?label(k.chords[0]):''};
// Preselects an operation in the Pages section; the ribbon and the section then call the same code.
export const pageOp=(op:string)=>window.dispatchEvent(new CustomEvent<string>('ig-pageop',{detail:op}));
export const formOp=(op:string)=>window.dispatchEvent(new CustomEvent<string>('ig-formop',{detail:op}));
export const emit=(cmd:Cmd)=>window.dispatchEvent(new CustomEvent<Cmd>('ig-cmd',{detail:cmd}));
export function useCommands(handlers:Partial<Record<Cmd,()=>void>>){
 const ref=useRef(handlers);ref.current=handlers;
 useEffect(()=>{const on=(e:Event)=>{ref.current[(e as CustomEvent<Cmd>).detail]?.()};
  window.addEventListener('ig-cmd',on);return ()=>window.removeEventListener('ig-cmd',on)},[])
}
