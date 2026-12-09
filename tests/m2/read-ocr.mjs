// Extract independent PDF.js search geometry in top-left viewport points.
import {readFile} from 'node:fs/promises';
import {getDocument,Util} from 'pdfjs-dist/legacy/build/pdf.mjs';
const task=getDocument({data:new Uint8Array(await readFile(process.argv[2])),isEvalSupported:false,useSystemFonts:false});
try{
  const p=await (await task.promise).getPage(1),view=p.getViewport({scale:1}),tc=await p.getTextContent();
  if(process.argv[3]){
    // UI shims for the headless viewer module only; search uses the real page.
    globalThis.window={requestAnimationFrame:cb=>setImmediate(cb)};
    globalThis.document={documentElement:{style:{}},createElement:()=>({style:{}})};
    const {EventBus,PDFFindController}=await import('pdfjs-dist/legacy/web/pdf_viewer.mjs');
    const bus=new EventBus(), finder=new PDFFindController({eventBus:bus,linkService:{page:1,pagesCount:1}});
    finder.setDocument(await task.promise);
    const done=new Promise((resolve,reject)=>{
      const timer=setTimeout(()=>reject(Error('PDF.js find timed out')),5000);
      bus.on('updatefindcontrolstate',e=>{if(e.state===0||e.state===1){clearTimeout(timer);resolve(e.state===0?1:0)}});
    });
    bus.dispatch('find',{query:process.argv[3],type:'again',caseSensitive:true,entireWord:false,findPrevious:false,highlightAll:true});
    console.log(await done);
  }else console.log(JSON.stringify(tc.items.filter(i=>i.str?.trim()).map(i=>{
    const [, , ,d,x,y]=Util.transform(view.transform,i.transform),s=tc.styles[i.fontName];
    return [x,y+d*s.ascent,x+i.width,y+d*s.descent];
  })));
}finally{await task.destroy()}
