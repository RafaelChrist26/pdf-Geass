export type BatchOp='compress'|'sanitize';
export function restoreRecipe(raw:string|null):BatchOp{
 try{const p=JSON.parse(raw??'null');return p?.v===1&&p.op==='sanitize'?'sanitize':'compress'}catch{return 'compress'}
}
