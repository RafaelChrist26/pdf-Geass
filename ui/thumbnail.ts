export function visiblePages(count:number,scroll:number,height:number,row:number){
  const first=Math.max(0,Math.floor(scroll/row)-1);
  const end=Math.min(count,Math.ceil((scroll+height)/row)+1);
  return Array.from({length:Math.max(0,end-first)},(_,i)=>first+i);
}
export function thumbnailSize(w:number,h:number){
  const scale=96/Math.max(w,h);
  return [Math.max(1,Math.round(w*scale)),Math.max(1,Math.round(h*scale))];
}
