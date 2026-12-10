import {readFile} from 'node:fs/promises';
import {getDocument} from 'pdfjs-dist/legacy/build/pdf.mjs';
const task=getDocument({data:new Uint8Array(await readFile(process.argv[2])),isEvalSupported:false});
try{const d=await task.promise,outline=[];for(const b of (await d.getOutline())||[])outline.push([b.title,1+await d.getPageIndex(b.dest[0])]);
console.log(JSON.stringify({outline,labels:await d.getPageLabels()}))}finally{await task.destroy()}
