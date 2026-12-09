import {readFile} from 'node:fs/promises';
import {getDocument} from 'pdfjs-dist/legacy/build/pdf.mjs';
const task=getDocument({data:new Uint8Array(await readFile(process.argv[2])),isEvalSupported:false});
try {
  const doc=await task.promise;
  const annotations=await (await doc.getPage(1)).getAnnotations();
  console.log(JSON.stringify(annotations.map(a=>[a.subtype,a.contentsObj.str])));
} finally {await task.destroy()}
