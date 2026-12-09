import {readFile,writeFile} from 'node:fs/promises';
import {getDocument, AnnotationMode} from 'pdfjs-dist/legacy/build/pdf.mjs';
import {createCanvas} from '@napi-rs/canvas';
const [src,out,n='1']=process.argv.slice(2);
const task=getDocument({data:new Uint8Array(await readFile(src)),isEvalSupported:false,useSystemFonts:false,
  standardFontDataUrl:new URL('../node_modules/pdfjs-dist/standard_fonts/',import.meta.url).pathname.replace(/^\/(\w:)/,'$1')});
try{
 const page=await (await task.promise).getPage(Number(n));
 const annotations=(await page.getAnnotations()).filter(a=>a.subtype!=='Popup').map(a=>{
   const obj={type:a.subtype,ap:a.hasAppearance,Rect:a.rect};
   if(a.subtype==='FreeText' && a.contentsObj?.str!=='HI')obj.text=a.contentsObj.str;
   if(a.lineCoordinates)obj.L=a.lineCoordinates;
   if(a.vertices)obj.Vertices=Array.from(a.vertices);
   if(a.quadPoints)obj.QuadPoints=Array.from(a.quadPoints);
   if(a.inkLists)obj.InkList=a.inkLists.map(v=>Array.from(v));
   return obj;
 });
 if(out){
   const viewport=page.getViewport({scale:2}), c=createCanvas(viewport.width,viewport.height);
   const ctx=c.getContext('2d');
   await page.render({canvasContext:ctx,viewport,annotationMode:AnnotationMode.ENABLE,intent:'print'}).promise;
   const rgba=ctx.getImageData(0,0,c.width,c.height).data;
   const rgb=Buffer.alloc(c.width*c.height*3);
   for(let i=0,j=0;i<rgba.length;i+=4){rgb[j++]=rgba[i];rgb[j++]=rgba[i+1];rgb[j++]=rgba[i+2]}
   await writeFile(out,Buffer.concat([Buffer.from(`P6\n${c.width} ${c.height}\n255\n`),rgb]));
 }
 console.log(JSON.stringify(annotations));
}finally{await task.destroy()}
