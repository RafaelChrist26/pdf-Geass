export type Zoom = number|'width'|'page';
export function scaleFor(zoom:Zoom,w:number,h:number,vw:number,vh:number){
  if(zoom==='width')return vw/w;
  if(zoom==='page')return Math.min(vw/w,vh/h);
  return zoom*96/72;
}
export function stepZoom(current:Zoom,direction:1|-1){
  const steps=[.25,.5,.75,1,1.25,1.5,2,3,4];
  const n=typeof current==='number'?current:1;
  return direction===1?(steps.find(s=>s>n)??4):([...steps].reverse().find(s=>s<n)??.25);
}
