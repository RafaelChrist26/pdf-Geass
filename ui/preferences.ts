export const commands=['import','png','text','archive','compare','batch','compareText','verify','regex','folder','comments'] as const;
export type Action=typeof commands[number];
export const names:Record<Action,string>={import:'Import PNG as PDF',png:'Export Page as PNG',text:'Export Text',archive:'Export PDF/A Candidate',compare:'Compare PDFs',batch:'Batch Compress',compareText:'Compare Native Text',verify:'Verify Redaction',regex:'Regex Search',folder:'Search Folder',comments:'Export Comments JSON'};
export function paletteActions(query:string,label:(a:Action)=>string):Action[]{
 const q=query.trim().toLocaleLowerCase();return commands.filter(a=>label(a).toLocaleLowerCase().includes(q))
}
export type Lang='mixed'|'id'|'en';
export type Profile={version:1,lang:Lang,theme:'light'|'dark',pins:Action[],keys:Partial<Record<Action,string>>};
export const defaults:Profile={version:1,lang:'mixed',theme:'light',pins:[],keys:{}};
export function bind(p:Profile,action:Action,key:string):Profile{
 const keys={...p.keys};delete keys[action];if(key){if(!/^[1-9]$/.test(key)||Object.values(keys).includes(key))throw Error('Shortcut sudah digunakan.');keys[action]=key}return {...p,keys}
}
export function restore(raw:string|null):Profile{
 try{const v=JSON.parse(raw||'null');if(!v||v.version!==1||!['mixed','en','id'].includes(v.lang)||!['light','dark'].includes(v.theme)||!Array.isArray(v.pins)||typeof v.keys!=='object'||v.keys===null)return defaults;
 let p:Profile={version:1,lang:v.lang,theme:v.theme,pins:commands.filter(c=>v.pins.includes(c)),keys:{}};
 for(const c of commands)if(v.keys[c])p=bind(p,c,v.keys[c]);return p}catch{return defaults}
}
export function lookup(p:Profile,e:Pick<KeyboardEvent,'key'|'ctrlKey'|'altKey'|'shiftKey'|'metaKey'>,editing:boolean):Action|null{
 return !editing&&e.ctrlKey&&e.altKey&&!e.shiftKey&&!e.metaKey?(commands.find(c=>p.keys[c]===e.key)??null):null
}
