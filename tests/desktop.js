// Injected only by the desktop-test build, never loaded by the shipped UI.
(async()=>{
 const q=s=>document.querySelector(s), all=s=>[...document.querySelectorAll(s)];
 const sleep=ms=>new Promise(ok=>setTimeout(ok,ms)), frame=()=>new Promise(ok=>requestAnimationFrame(ok));
 const deadline=async(f,label)=>{const start=performance.now();while(!f()){
   if(performance.now()-start>12000)throw Error(label+': '+document.body.innerText.slice(-300));await frame()
 }};
 const report=result=>window.__TAURI_INTERNALS__.invoke('test_report',{result});
 const assert=(condition,label)=>{if(!condition)throw Error(label)};
 const open=()=>q('[data-cmd=open]').click();
 const page=p=>q('[aria-label="Page '+p+'"]').click();
 const ready=async(p,old)=>{await deadline(()=>{
   const tiles=all('.paper canvas');
   return tiles.length>0 && tiles.every(c=>c.dataset.ready && c.dataset.ready.split(':')[1]===String(p-1)
    && (!old || c.dataset.ready.split(':')[0]!==old));
 },'page '+p);await frame()};
 const selectZoom=value=>{const s=q('[data-id=zoom]');s.value=value;s.dispatchEvent(new Event('change',{bubbles:true}))};
 try{
   await deadline(()=>q('[data-cmd=open]'),'startup');
   await sleep(500);
   if(window.IG_UTILITY==='profile-write'||window.IG_UTILITY==='profile-read'){
     const metric=element=>{
       const style=getComputedStyle(element);
       const lum=s=>{const rgb=s.match(/[\d.]+/g).slice(0,3).map(x=>Number(x)/255).map(x=>x<=.04045?x/12.92:((x+.055)/1.055)**2.4);return .2126*rgb[0]+.7152*rgb[1]+.0722*rgb[2]};
       const a=lum(style.color),b=lum(style.backgroundColor);return (Math.max(a,b)+.05)/(Math.min(a,b)+.05)
     };
     const prefs=q('[data-id=prefs]'),ratio=metric(prefs);
     assert(ratio>=4.5,'Preferences text contrast: '+ratio);
     prefs.click();await frame();
     if(window.IG_UTILITY==='profile-write'){
       assert(q('[data-pref=theme]').value==='light','fresh profile required');
       for(const [s,v] of [['[data-pref=theme]','dark'],['[data-pref=lang]','id'],['[data-shortcut=text]','7']]){
         const el=q(s);el.value=v;el.dispatchEvent(new Event('change',{bubbles:true}));await frame()
       }
       q('[data-toggle=text]').click();await frame();q('[data-id=prefs-close]').click();await sleep(1200)
     }else{
       assert(prefs.textContent==='Preferensi'&&q('[data-pref=lang]').value==='id','restored language');
       assert(document.documentElement.dataset.theme==='dark'&&q('[data-pin=text]')&&q('[data-shortcut=text]').value==='7','restored theme/pin/shortcut')
     }
     await report({profile:window.IG_UTILITY,ratio});return
   }
   if(window.IG_UTILITY==='idle'||window.IG_UTILITY==='idle-win'){
     const start=Date.now();await sleep(10000);
     assert(q('[data-cmd=open]')&&!q('canvas'),'idle with no document');await report({start,stop:Date.now()});return
   }
   const result={dpr:devicePixelRatio,open:[],miss:[],hit:[],zoom:[],pan:[],openedAt:Date.now()};
   const start=performance.now();open();await ready(1);result.open.push(performance.now()-start);
   assert(q('[aria-label="Save Searchable Copy"]')&&!document.body.innerText.includes('OCR Windows: ditunda.'),'OCR must be available on Linux and Windows');
   if(window.IG_UTILITY==='offline'){
     q('[data-info=about]').click();await deadline(()=>q('dialog[open] pre'),'offline notices');
     const select=q('dialog[open] select');const name=navigator.userAgent.includes('Windows NT')?'notices/product/webview2-sdk-1.0.3800.47/LICENSE.txt':'notices/product/LICENSE';
     select.value=name;select.dispatchEvent(new Event('change',{bubbles:true}));await frame();assert(q('dialog[open] pre').textContent.length>700,'license readable without network');
     q('dialog[open] button').click();q('[data-info=access]').click();await deadline(()=>q('dialog[open] dl'),'access check');assert(q('dialog[open]').textContent.includes('pdf_ua_verifiedfalse'),'not a PDF/UA certificate');q('dialog[open] button').click();
     q('[data-batch=wizard]').click();const s=q('[data-batch=op]');s.value='sanitize';s.dispatchEvent(new Event('change',{bubbles:true}));await frame();
     all('dialog[open] button').find(b=>b.textContent==='Save recipe').click();q('[data-batch=wizard]').click();assert(q('[data-batch=op]').value==='sanitize','restored saved recipe');
     all('dialog[open] button').find(b=>b.textContent==='Review batch').click();await frame();all('dialog[open] button').find(b=>b.textContent==='Choose files').click();
     await deadline(()=>q('footer').textContent.includes('marked.sanitized.pdf'),'explicit batch execution');
     await report({ms:0});return
   }
   if(['content-image','content-form','content-stamp'].includes(window.IG_UTILITY)){
     const op={'content-image':'image-place','content-form':'calculate','content-stamp':'stamp'}[window.IG_UTILITY];
     const sel=q('[data-content=op]');sel.value=op;sel.dispatchEvent(new Event('change',{bubbles:true}));await frame();
     for(const [field,v] of op==='image-place'?[['rect','6,2,10,8']]:op==='calculate'?[['original','Total'],['value','Units * Rate']]:[['value','Review']]){
       const el=q('[data-content='+field+']');Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'value').set.call(el,v);el.dispatchEvent(new Event('input',{bubbles:true}));await frame()
     }
     q('[data-content=save]').click();await deadline(()=>q('footer').textContent.endsWith('result.pdf'),'content output');await report({ms:0});return
   }
   if(window.IG_UTILITY==='content'){
     page(2);await ready(2);
     for(const [field,v] of [['original','leaf'],['value','fern']]){
       const el=q('[data-content='+field+']');Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'value').set.call(el,v);el.dispatchEvent(new Event('input',{bubbles:true}));await frame()
     }
     q('[data-content=save]').click();await deadline(()=>q('footer').textContent.endsWith('result.pdf'),'edit block copy');
     await report({ms:0});return
   }
   if(window.IG_UTILITY==='long'){
     const t=performance.now(),side=q('aside');side.scrollTop=side.scrollHeight;
     await deadline(()=>q('[aria-label="Page 1001"]'),'last thumbnail');page(1001);await ready(1001);
     assert(all('aside button').length<32,'thumbnails must stay virtualized');
     await report({open_ms:result.open[0],jump_ms:performance.now()-t});return
   }
   if(window.IG_UTILITY==='review'){
     for(const el of all('button,input:not([type=hidden]),select,textarea,dialog')){
       const text=el.getAttribute('aria-label')||document.getElementById(el.getAttribute('aria-labelledby'))?.textContent||
         el.labels?.[0]?.textContent||(el.tagName==='BUTTON'?el.textContent:'');
       assert(!!text?.trim(),'unnamed '+el.tagName)
     }
     window.dispatchEvent(new KeyboardEvent('keydown',{key:'P',ctrlKey:true,shiftKey:true,bubbles:true}));
     await deadline(()=>q('dialog[open] [data-command=verify]'),'palette verify');
     q('[data-command=verify]').click();
     await deadline(()=>q('footer').textContent.includes('embedded streams: 1'),'report attachments');
     const msg=q('footer').textContent;assert(msg.includes('Info: true')&&msg.includes('XMP/metadata streams: 1')&&msg.includes('multiple EOF markers: true')&&!msg.includes('secret-'),'typed metadata without content');
     window.dispatchEvent(new KeyboardEvent('keydown',{key:'P',ctrlKey:true,shiftKey:true,bubbles:true}));
     q('[data-command=regex]').click();const el=q('dialog[open] input');
     Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'value').set.call(el,'(?i)lea[f]');
     el.dispatchEvent(new Event('input',{bubbles:true}));await frame();q('dialog[open] form button').click();
     await deadline(()=>q('footer').textContent.includes('1 (2), 2 (1)'),'regex page counts');
     window.dispatchEvent(new KeyboardEvent('keydown',{key:'P',ctrlKey:true,shiftKey:true,bubbles:true}));
     await deadline(()=>q('dialog[open] [data-command=folder]'),'folder palette');q('[data-command=folder]').click();
     const input=q('dialog[open] input');assert(document.activeElement===input,'focus starts at pattern');
     Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'value').set.call(input,'(?i)leaf');input.dispatchEvent(new Event('input',{bubbles:true}));await frame();
     q('dialog[open] form button').click();await deadline(()=>q('footer').textContent.includes('one.pdf: 1 (2), 2 (1)'),'top-level folder');
     assert(q('footer').textContent.includes('broken.pdf: unreadable')&&!q('footer').textContent.includes('hidden.pdf'),'folder omissions');
     await report({ms:0});return
   }
   if(window.IG_UTILITY){
     const op=window.IG_UTILITY;
     const pick=async(el,val)=>{el.value=val;el.dispatchEvent(new Event('change',{bubbles:true}));await frame()};
     if(op==='prefs'){
       const dialog=()=>q('dialog[open]');q('[data-id=prefs]').click();
       await pick(q('[data-pref=lang]'),'id');await deadline(()=>dialog().textContent.includes('Preferensi'),'Indonesian labels');
       await pick(q('[data-pref=theme]'),'dark');await deadline(()=>document.documentElement.dataset.theme==='dark','dark palette');
       q('[data-toggle=text]').click();await pick(q('[data-shortcut=text]'),'7');q('[data-id=prefs-close]').click();await frame();
       assert(q('[data-pin=text]').textContent==='Ekspor teks','pinned localized command');
       const t=performance.now();window.dispatchEvent(new KeyboardEvent('keydown',{key:'7',ctrlKey:true,altKey:true,bubbles:true}));
       await deadline(()=>q('footer').textContent.endsWith('result.txt'),'custom shortcut');
       q('[data-id=prefs]').click();await pick(q('[data-pref=lang]'),'en');await deadline(()=>dialog().textContent.includes('Restore defaults'),'English labels');
       const stored=JSON.parse(localStorage.getItem('ig.preferences.v1'));assert(stored.keys.text==='7'&&stored.theme==='dark','persisted profile');
       all('dialog[open] button').find(b=>b.textContent==='Restore defaults').click();q('[data-id=prefs-close]').click();await frame();
       await report({ms:performance.now()-t});return
     }
     const choice=op.startsWith('compare-')?'compare':op;await pick(q('[data-id=utility]'),choice);
     const t=performance.now();q('[data-id=run-utility]').click();if(op==='archive'){await deadline(()=>q('dialog[open] [data-confirm=archive]'),'archive confirmation');q('[data-confirm=archive]').click()}
     await deadline(()=>{const s=q('footer').textContent;return op==='batch'?s.includes('Gagal'):op==='compareText'?s.includes('teks asli'):op.startsWith('compare')?/144 dpi/.test(s):/result\.(pdf|png|txt)$/.test(s)},'utility '+op);
     await report({ms:performance.now()-t,message:q('footer').textContent});return;
   }
   if(window.IG_OCR){
     const find=async value=>{
       const el=q('[data-id=find]');Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'value').set.call(el,value);
       el.dispatchEvent(new Event('input',{bubbles:true}));await frame()
     };
     const phrase=window.IG_OCR==='ind'?'hijau menyimpan':'green library',native='Native page';
     // Page 1 is a scan and page 2 is native text. Before OCR only the native page is searchable.
     await find(phrase);await deadline(()=>/^0/.test(q('output').textContent),'no hit in the scan');assert(!q('mark'),'scan must not highlight');
     await find(native);await deadline(()=>q('output').textContent==='1/1'&&q('mark'),'native text on page 2 before OCR');await deadline(()=>q('footer').textContent.includes('2 / 2'),'native hit is on page 2');
     await find('');
     const language=q('[aria-label="OCR language"]');language.value=window.IG_OCR;language.dispatchEvent(new Event('change',{bubbles:true}));await frame();
     const t=performance.now();q('[aria-label="Save Searchable Copy"]').click();
     await deadline(()=>q('footer').textContent.includes('Salinan OCR tersimpan')||q('footer').textContent.includes('belum terpasang'),'OCR outcome');
     if(q('footer').textContent.includes('belum terpasang')){
       // No recognizer for this language: clear reason, no file, no fallback to another language, and the button stays usable.
       assert(q('footer').textContent.includes('Language.OCR'),'message must give the official install step');
       assert(!q('[aria-label="Save Searchable Copy"]').disabled,'button must stay usable after a failure');
       await report({outcome:'missing',message:q('footer').textContent.slice(0,400),ms:performance.now()-t});return;
     }
     const ms=performance.now()-t;
     // A second save to the same destination is refused and leaves the copy alone.
     q('[aria-label="Save Searchable Copy"]').click();
     await deadline(()=>q('footer').textContent.includes('Pilih nama baru'),'existing destination is not overwritten');
     // Close and reopen the saved copy, then find the phrase with Ctrl+F on the right page.
     q('[data-cmd=open]').click();
     await deadline(()=>q('footer').textContent.includes('annotated.pdf'),'reopened copy');
     window.dispatchEvent(new KeyboardEvent('keydown',{key:'f',ctrlKey:true,bubbles:true}));await frame();
     assert(document.activeElement===q('[data-id=find]'),'Ctrl+F focuses the find box');
     await find(phrase);
     await deadline(()=>q('output').textContent==='1/1'&&q('mark'),'phrase found in the searchable copy');
     await deadline(()=>q('footer').textContent.includes('1 / 2'),'hit on page 1');
     // The native page keeps exactly one copy of its text.
     await find(native);await deadline(()=>q('output').textContent==='1/1'&&q('footer').textContent.includes('2 / 2'),'native text found once, on page 2');
     await report({ms,dpr:devicePixelRatio});return;
   }
   const input=q('[data-id=find]');
   Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'value').set.call(input,'LeAf');
   input.dispatchEvent(new Event('input',{bubbles:true}));
   await deadline(()=>q('output').textContent==='1/3' && q('mark'),'search');
   q('[aria-label="Next result"]').click();await deadline(()=>q('output').textContent==='2/3','next');
   q('[aria-label="Next result"]').click();await ready(2);await deadline(()=>q('mark'),'rotated hit');
   selectZoom('width');selectZoom('page');selectZoom('1.5');
   await deadline(()=>q('.paper canvas')?.dataset.ready?.split(':')[2]===String(Math.round(300*2*devicePixelRatio)),'zoom generation');
   await deadline(()=>all('aside canvas[data-ready]').length===3,'thumbnails');
   page(3);await ready(3);assert(!q('mark'),'stale highlight');
   result.viewport=[q('.viewport').clientWidth,q('.viewport').clientHeight];
   if(!window.IG_BENCH&&!window.IG_PAGES&&!window.IG_FORMS&&!window.IG_REDACT){
     page(2);await ready(2);
     const tool=q('[aria-label="Annotation tool"]');assert(tool,'M2 toolbar unavailable');
     // The ribbon button and the tool list drive one state; Undo, Redo and Save also answer to their shortcuts.
     const key=(k,o={})=>window.dispatchEvent(new KeyboardEvent('keydown',{key:k,ctrlKey:true,bubbles:true,...o}));
     q('[data-tool=Square]').click();await frame();
     assert(q('[data-tool=Square]').getAttribute('aria-pressed')==='true'&&tool.value==='Square','ribbon tool button must select the tool');
     await deadline(()=>q('svg[data-editable="true"]'),'annotation surface');
     const svg=q('svg[data-editable="true"]'),box=svg.getBoundingClientRect();
     for(const [event,pos] of [['pointerdown',.15],['pointermove',.5],['pointerup',.5]]){
       svg.dispatchEvent(new PointerEvent(event,{bubbles:true,pointerId:1,button:0,clientX:box.x+box.width*pos,clientY:box.y+box.height*pos}));
       await frame()
     }
     await deadline(()=>q('[data-annotation="Square"]'),'rotated shape');
     key('z');await deadline(()=>!q('[data-annotation="Square"]'),'undo (Ctrl+Z)');
     key('y');await deadline(()=>q('[data-annotation="Square"]'),'redo (Ctrl+Y)');
     q('[aria-label="Undo"]').click();await deadline(()=>!q('[data-annotation="Square"]'),'undo button');
     q('[aria-label="Redo"]').click();await deadline(()=>q('[data-annotation="Square"]'),'redo button');
     page(1);await ready(1);
     const choose=async kind=>{tool.value=kind;tool.dispatchEvent(new Event('change',{bubbles:true}));await frame();await deadline(()=>q('svg[data-editable="true"]'),'activate '+kind)};
     const draw=async(kind,coordinates)=>{
       const el=q('svg[data-editable="true"]'),b=el.getBoundingClientRect();
       const fire=(event,[x,y])=>el.dispatchEvent(new PointerEvent(event,{bubbles:true,pointerId:2,button:0,clientX:b.x+b.width*x/200,clientY:b.y+b.height*(300-y)/300}));
       if(kind==='Polygon'){
         for(const pt of coordinates){fire('pointerdown',pt);fire('pointerup',pt);await frame()}
         el.dispatchEvent(new KeyboardEvent('keydown',{key:'Enter',bubbles:true}));
       }else{
         fire('pointerdown',coordinates[0]);const after=el.getBoundingClientRect();assert(Math.abs(after.top-b.top)<1&&Math.abs(after.left-b.left)<1,'page moved during pointer focus: '+kind+' dy='+Math.round(after.top-b.top));for(const pt of coordinates.slice(1)){fire('pointermove',pt);await frame()}
         const end=el.getBoundingClientRect();assert(Math.abs(end.top-b.top)<1&&Math.abs(end.left-b.left)<1,'page moved before pointer up: '+kind+' dy='+Math.round(end.top-b.top));fire('pointerup',coordinates.at(-1));
       }
       await deadline(()=>q('[data-annotation="'+kind+'"]'),kind);
     };
     const shapes={Highlight:[[23,184],[53,184]],Underline:[[23,184],[53,184]],StrikeOut:[[23,184],[53,184]],
       Text:[[140,160],[140,160]],FreeText:[[12,210],[188,240]],Line:[[12,76],[80,95]],
       Polygon:[[82,75],[99,95],[116,72]],Circle:[[124,76],[147,96]],Ink:[[154,76],[164,95],[176,80]]};
     for(const [kind,pts] of Object.entries(shapes)){
       await choose(kind);
       if(kind==='Text'||kind==='FreeText'){
         const el=q('textarea');Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype,'value').set.call(el,'Halo, ini teks é ñ');
         el.dispatchEvent(new Event('input',{bubbles:true}));await frame();
       }
       if(kind==='Line'){
         const el=q('svg[data-editable="true"]');el.focus();
         for(const key of [' ','ArrowRight','ArrowDown','Enter']){el.dispatchEvent(new KeyboardEvent('keydown',{key,bubbles:true}));await frame()}
         await deadline(()=>q('[data-annotation="Line"]'),'keyboard line');
       }else await draw(kind,pts);
     }
     result.saveStart=Date.now();const t0=performance.now();
     q('[aria-label="Save Annotated Copy"]').click();await deadline(()=>q('footer').textContent.includes('Salinan tersimpan'),'safe publication');
     result.saveMs=performance.now()-t0;result.saveEnd=Date.now();
     // A second save to the same native-test destination must preserve the first copy.
     q('[aria-label="Undo"]').click();await frame();key('s');
     await deadline(()=>q('footer').textContent.includes('sudah ada'),'no-clobber (Ctrl+S takes the same safe path)');
     assert(!q('[aria-label="Save Annotated Copy"]').disabled,'failed save discarded edits');
   }
   if(window.IG_PAGES){
     await deadline(()=>q('[aria-label="Page operation"]'),'page operation');
     const op=q('[aria-label="Page operation"]'),ribbon=q('[data-pageop="'+window.IG_PAGES+'"]');
     if(ribbon){ribbon.click();await frame();assert(op.value===window.IG_PAGES,'ribbon must preselect the same page operation')}
     else{op.value=window.IG_PAGES;op.dispatchEvent(new Event('change',{bubbles:true}));await frame()}
     const input=q('[aria-label="Page numbers"]');if(input){Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'value').set.call(input,window.IG_PAGES==='split'?'1':'3,1,2');input.dispatchEvent(new Event('input',{bubbles:true}));await frame()}
     const t=performance.now();q('[aria-label="Save Page Copy"]').click();await deadline(()=>q('footer').textContent.includes('Salinan halaman tersimpan'),'page publication');result.ms=performance.now()-t;
   }
   if(window.IG_REDACT){
     page(2);await ready(2);
     await deadline(()=>q('[aria-label="Mark redaction"]'),'redaction controls');
     // The ribbon only reveals and focuses the mask field; it never exports or marks by itself.
     q('[data-protect=mask]').click();await deadline(()=>document.activeElement===q('[data-field=mask]'),'ribbon focuses mask field');assert(!q('.paper [data-redaction]'),'ribbon must not mark');
     q('[aria-label="Mark redaction"]').click();await deadline(()=>q('.paper [data-redaction]'),'visible mask');
     q('[aria-label="Export Redacted Copy"]').click();await deadline(()=>q('dialog[open]'),'explicit confirmation');
     const t=performance.now();q('dialog[open] [aria-label="Confirm Redaction"]').click();await deadline(()=>q('footer').textContent.includes('Salinan redaksi tersimpan'),'redaction publication');result.ms=performance.now()-t;
   }
   if(window.IG_FORMS){
     await deadline(()=>q('[aria-label="Form operation"]'),'form operation');
     q('[data-formop=flatten]').click();await frame();assert(q('[aria-label="Form operation"]').value==='flatten','ribbon preselects flatten');
     q('[data-formop=create]').click();await frame();assert(q('[aria-label="Form operation"]').value==='create','ribbon preselects create');
     for(const [label,value] of [['Field name','Owner'],['Field value','Halo é']]){
       const el=q('[aria-label="'+label+'"]');Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'value').set.call(el,value);el.dispatchEvent(new Event('input',{bubbles:true}));await frame()
     }
     const t=performance.now();q('[aria-label="Save Form Copy"]').click();
     await deadline(()=>q('footer').textContent.includes('Salinan form tersimpan'),'form publication');result.ms=performance.now()-t;
   }
   if(window.IG_BENCH){
     for(let i=0;i<30;i++){
       selectZoom('1');await ready(3);const old=q('.paper canvas').dataset.ready.split(':')[0];
       let t=performance.now();open();await ready(1,old);result.open.push(performance.now()-t);
       t=performance.now();page(3);await ready(3);result.miss.push(performance.now()-t);
       page(1);await ready(1);t=performance.now();page(3);await ready(3);result.hit.push(performance.now()-t);
       t=performance.now();selectZoom('1.5');
       await deadline(()=>all('.paper canvas').length && all('.paper canvas').every(c=>c.dataset.ready?.split(':')[2]===String(Math.round(2400*devicePixelRatio))),'large zoom');await frame();
       result.zoom.push(performance.now()-t);
       t=performance.now();q('.viewport').scrollTop=1100;
       await deadline(()=>all('.paper canvas').length && all('.paper canvas').every(c=>Number(c.dataset.ready?.split(':')[5])>=1024),'large pan');await frame();result.pan.push(performance.now()-t);
     }
   }
   await report(result);
 }catch(e){await report({error:String(e)})}
})()
