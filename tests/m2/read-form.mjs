import {readFile} from 'node:fs/promises';import {getDocument} from 'pdfjs-dist/legacy/build/pdf.mjs';import {createCanvas} from '@napi-rs/canvas';
const task=getDocument({data:new Uint8Array(await readFile(process.argv[2])),isEvalSupported:false,useSystemFonts:false,standardFontDataUrl:new URL('./node_modules/pdfjs-dist/standard_fonts/',import.meta.url).pathname.replace(/^\/(\w:)/,'$1')});
try{const doc=await task.promise,rows=[];for(let n=1;n<=doc.numPages;n++){const page=await doc.getPage(n);const v=page.getViewport({scale:.5}),c=createCanvas(Math.ceil(v.width),Math.ceil(v.height));await page.render({canvasContext:c.getContext('2d'),viewport:v}).promise;
for(const a of await page.getAnnotations())if(a.subtype==='Widget')rows.push({name:a.fieldName,value:Array.isArray(a.fieldValue)?a.fieldValue[0]:a.fieldValue})}
console.log(JSON.stringify(rows))}finally{await task.destroy()}
