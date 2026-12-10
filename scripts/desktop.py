"""Execute smoke/benchmark in the real release WebView with a test-only file picker."""
import hashlib
import json
import os
import platform
from pathlib import Path
import subprocess
import sys
import tempfile
import time
ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / 'tests'))
from fixture import pdf

def pss(root):
    # Linux descendants can have children on any thread, not only the leader.
    todo=[root]; seen=set(); total=0; rss=0; missing=[]; roles=[]
    while todo:
        pid=todo.pop()
        if pid in seen: continue
        seen.add(pid)
        base=Path('/proc')/str(pid)
        try:
            roles.append((base/'comm').read_text().strip())
            for f in (base/'task').glob('*/children'):
                todo.extend(map(int,f.read_text().split()))
            status=(base/'status').read_text().splitlines()
            rss+=int(next(v for v in status if v.startswith('VmRSS:')).split()[1])
            values=(base/'smaps_rollup').read_text().splitlines()
            total+=int(next(v for v in values if v.startswith('Pss:')).split()[1])
        except (OSError,StopIteration): missing.append(pid)
    return {'unix_ms':round(time.time()*1000),'pss_kib':total,'rss_kib':rss,'roles':sorted(roles),'members':sorted(seen),'unreadable':missing,'processes':len(seen)}

with tempfile.TemporaryDirectory() as d:
    fixture=Path(d)/'Berkas uji é.pdf'
    util=next((v.partition('=')[2] for v in sys.argv if v.startswith('--utility=')),None)
    ocr=next((l for l in ('eng','ind') if '--ocr-'+l in sys.argv),None)
    if ocr:
        sys.path.insert(0,str(ROOT/'tests/m4'))
        from test_ocr import scan,render,search_hits,SENTENCES,mixed,NATIVE
        data=mixed(SENTENCES[ocr])  # page 1 scan, page 2 native text
    elif util in ('content-image','content-form'):
        sys.path.insert(0,str(ROOT/'tests/m7'))
        if util=='content-image':
            from test_image_edit import image
            data=image(bytes([255,0,0]))
        else:
            from test_calculation import fields
            data=fields()
    elif util=='long':
        sys.path.insert(0,str(ROOT/'tests/m6'));from long_fixture import document
        data=document()
    else:data=pdf(raw_image='--compress' in sys.argv)
    fixture.write_bytes(data)
    report=Path(d)/'report.json'
    bench='--bench' in sys.argv
    pages=next((op for flag,op in [('--pages','reorder'),('--split','split'),('--merge','merge'),('--compress','compress')] if flag in sys.argv),None)
    forms='--forms' in sys.argv
    redact='--redact' in sys.argv
    save_trial='--save-trial' in sys.argv
    binary=Path(os.environ.get('IG_DESKTOP_BINARY',ROOT/('src-tauri/target/release/pdf-geass'+('.exe' if os.name=='nt' else ''))))
    env=dict(os.environ,IG_TEST_FIXTURE=str(fixture),IG_TEST_REPORT=str(report),IG_TEST_DEST=str(Path(d)/'annotated.pdf'),IG_BENCH=str(int(bench)))
    if util:
        sys.path.insert(0,str(ROOT/'tests/m5'))
        from test_media import png_rgba
        folder=Path(d);kind='txt' if util in ('text','prefs') else 'png' if util=='png' else 'pdf'
        target=folder/('result.'+kind);env['IG_TEST_UTILITY']=util;env['IG_TEST_DEST']=str(target)
        if util=='offline':
            sys.path.insert(0,str(ROOT/'tests/m4'));from test_pixels import page_fixture
            batchsrc=folder/'marked.pdf';batchsrc.write_bytes(page_fixture());env['IG_TEST_INPUTS']=json.dumps([str(batchsrc)]);env['IG_TEST_DEST']=str(folder)
        if util=='review':
            search=folder/'search';search.mkdir();(search/'one.pdf').write_bytes(data);(search/'broken.pdf').write_bytes(b'%PDF-bad')
            (search/'nested').mkdir();(search/'nested/hidden.pdf').write_bytes(data);env['IG_TEST_SEARCH_FOLDER']=str(search)
            sys.path.insert(0,str(ROOT/'tests/m4'));from test_pixels import page_fixture
            review=folder/'review.pdf';review.write_bytes(page_fixture());env['IG_TEST_INPUTS']=json.dumps([str(review)])
        if util=='import':
            source=folder/'source.png';source.write_bytes(png_rgba());env['IG_TEST_INPUTS']=json.dumps([str(source)])
        if util.startswith('compare'):
            other=folder/'other.pdf';other.write_bytes(data if util=='compare-same' else data.replace(b'Leaf LEAF',b'Very GOOD'));env['IG_TEST_INPUTS']=json.dumps([str(other)])
        if util=='batch':
            paths=[folder/(v+'.pdf') for v in ('one','broken','existing')]
            for f,b in zip(paths,[pdf(raw_image=True),b'%PDF-bad',pdf(raw_image=True)]):f.write_bytes(b)
            checksrc=[hashlib.sha256(p.read_bytes()).digest() for p in paths]
            (folder/'existing.compressed.pdf').write_bytes(b'keep');env['IG_TEST_INPUTS']=json.dumps(list(map(str,paths)));env['IG_TEST_DEST']=d
    if ocr:env['IG_TEST_OCR']=ocr;env['IG_TEST_REOPEN']='1'
    if redact:env['IG_TEST_REDACT']='1'
    if forms:env['IG_TEST_FORMS']='1'
    if pages:env['IG_TEST_PAGES']=pages
    if pages=='split':env['IG_TEST_DEST']=d
    if pages=='merge':
        extra=Path(d)/'extra.pdf';second=data.replace(b'Leaf LEAF',b'Part PART');extra.write_bytes(second)
        env['IG_TEST_EXTRA']=str(extra)
    args=[binary]
    if util=='idle':
        if platform.system()!='Linux':raise RuntimeError('Idle tracer requires Linux')
        args=['strace','-ff','-qq','-ttt','-e','trace=connect,sendto,sendmsg,sendmmsg','-o',str(Path(d)/'trace'),*args]
    p=subprocess.Popen(args,env=env,cwd=d)
    sampler=None
    if util=='idle-win':
        sampler=subprocess.Popen(['pwsh','-NoProfile','-NonInteractive','-File',str(ROOT/'scripts/idle-windows.ps1'),str(p.pid)],stdout=subprocess.PIPE)
    samples=[];start=time.monotonic()
    try:
        while p.poll() is None and not report.exists():
            if time.monotonic()-start>(240 if bench else 45):raise RuntimeError('desktop timeout')
            if bench or save_trial:samples.append(pss(p.pid))
            time.sleep(.025 if save_trial else .1)
        p.wait(timeout=10)
        result=json.loads(report.read_text(encoding='utf-8'))
        if 'error' in result:raise RuntimeError(result['error'])
        if fixture.read_bytes()!=data:raise RuntimeError('source modified')
        if ocr and result.get('outcome')=='missing':
            # Windows only: the OS has no recognizer for this language. The UI said so; nothing may be published.
            assert os.name=='nt','only Windows can lack a recognizer'
            leftovers=sorted(x.name for x in Path(d).iterdir() if x.name not in (fixture.name,report.name))
            assert leftovers==[],f'failed OCR left files behind: {leftovers}'
            print('OCR_RECOGNIZER_MISSING_OK '+json.dumps(dict(lang=ocr,message=result.get('message'))));sys.exit(0)
        if util=='idle-win':
            raw=sampler.communicate(timeout=30)[0];assert sampler.returncode==0
            samples=[s for s in json.loads(raw) if result['start']<=s['time'] and s['end']<=result['stop'] and s['processes']>1]
            evidence={'samples':len(samples),'window_ms':result['stop']-result['start'],'max_nonlocal_peers':max((s['nonlocal'] for s in samples),default=None),'peer_kinds':sorted({k for s in samples for k in s['kinds']})}
            print('M8_IDLE_WINDOWS '+json.dumps(evidence));assert len(samples)>=2 and evidence['max_nonlocal_peers']==0;sys.exit(0)
        if util=='idle':
            from idle_trace import audit
            evidence=audit(list(Path(d).glob('trace.*')),result['start'],result['stop'])
            print('M8_IDLE '+json.dumps(evidence));assert evidence['non_loopback']==0;sys.exit(0)
        if util=='offline':
            sanitized=folder/'marked.sanitized.pdf';assert batchsrc.read_bytes()==page_fixture()
            check=sanitized.read_bytes();assert b'secret-xmp' not in check and b'secret-old-replaced' not in check
            assert b'private.txt' in subprocess.check_output(['pdfdetach','-list',sanitized])
            assert b'secret-visible' in subprocess.check_output(['pdftotext',sanitized,'-'])
            pdfjs=json.loads(subprocess.check_output(['node',ROOT/'tests/m2/read-pages.mjs',sanitized]).decode().strip().splitlines()[-1]);assert 'secret-visible' in pdfjs[0]['text']
            print('M8_GUI offline notices, structure signals, saved recipe and explicit batch output: pass');sys.exit(0)
        if util in ('profile-write','profile-read'):
            assert result['profile']==util and result['ratio']>=4.5
            print('M5_PROFILE '+json.dumps(result))
            sys.exit(0)
        if util:
            if util=='long':
                print('M6_LONG '+json.dumps(dict(open_ms=result['open_ms'],jump_ms=result['jump_ms'],bytes=len(data),pss_kib=max((s['pss_kib'] for s in samples),default=None))))
                sys.exit(0)
            if util=='review':
                assert review.read_bytes()==page_fixture()
                print('M6_GUI review + palette + regex: pass')
                sys.exit(0)
            if util in ('content-image','content-form','content-stamp'):
                sys.path.insert(0,str(ROOT/'tests/m7'));from test_content import rows
                result=target.read_bytes();js,_=rows(result,'--pixels')
                if util=='content-image':
                    from test_image_edit import pixel
                    assert pixel(result,3,7)==b'\xff'*3 and pixel(result,7,7)==bytes([255,0,0])
                elif util=='content-stamp':
                    assert js[0]['annotations'][0]['subtype']=='Stamp'
                    assert subprocess.check_output(['pdftoppm','-f','1','-l','1','-scale-to','200',target])!=subprocess.check_output(['pdftoppm','-f','1','-l','1','-scale-to','200',fixture])
                else:assert next(v['fieldValue'] for v in js[0]['annotations'] if v.get('fieldName')=='Total')=='42'
                print('M7_GUI '+util+': pass');sys.exit(0)
            if util=='content':
                sys.path.insert(0,str(ROOT/'tests/m7'));from test_content import rows
                js,pop=rows(target.read_bytes());assert js[1]['text']=='fern' and 'fern' in pop and 'leaf' not in pop
                print('M7_GUI saved actual text replacement, both readers passed');sys.exit(0)
            if util=='batch':
                assert checksrc==[hashlib.sha256(p.read_bytes()).digest() for p in paths]
                assert (folder/'existing.compressed.pdf').read_bytes()==b'keep'
                assert (folder/'one.compressed.pdf').is_file() and not (folder/'broken.compressed.pdf').exists()
                assert result['message'].count('OK — ')==1 and result['message'].count('Gagal — ')==2, ascii(result['message'])
                from test_compress import fidelity
                fidelity(paths[0].read_bytes(),(folder/'one.compressed.pdf').read_bytes())
            elif util.startswith('compare'):
                assert result['message']==('Identik pada raster 144 dpi' if util=='compare-same' else 'Halaman berbeda (teks asli): 1' if util=='compareText' else 'Halaman berbeda (144 dpi): 1')
            elif util in ('text','prefs'):
                s=target.read_text(encoding='utf8');assert 'Leaf LEAF café' in s and len(s.split('\x0c'))==3
            elif util=='png':
                worker=Path(os.getenv('IG_RUNTIME',ROOT/'src-tauri/runtime'))/('ig-worker'+('.exe' if os.name=='nt' else ''))
                raw=subprocess.check_output([worker],input=b'%d\n'%len(data)+data+b'pixels 0\n')
                _,dims,rgb=raw.split(b'\n',2);w,h,*_=json.loads(dims)
                assert json.loads(subprocess.check_output(['node',ROOT/'tests/m2/png-rgb.mjs',target]))==[w,h,hashlib.sha256(rgb).hexdigest()]
            else:
                rows=json.loads(subprocess.check_output(['node',ROOT/'tests/m2/read-pages.mjs',target]).decode().strip().splitlines()[-1])
                if util=='archive':
                    assert len(rows)==3 and not any(p['text'] for p in rows);subprocess.run([sys.executable,ROOT/'scripts/check-archive.py',target],check=True)
                else:
                    assert source.read_bytes()==png_rgba() and rows[0]['view']==[0,0,1,.5]
                    subprocess.run(['pdfimages',target,folder/'image'],check=True);assert (folder/'image-000.ppm').read_bytes().endswith(bytes((255,0,0,255,255,255)))
            print('M5_GUI '+json.dumps(dict(op=util,ms=result['ms'],pss_kib=max((s['pss_kib'] for s in samples),default=None))))
            sys.exit(0)
        if (forms or (pages and pages!='compress')) and save_trial:
            print('M3_TRIAL '+json.dumps(dict(ms=result['ms'],pss_kib=max(s['pss_kib'] for s in samples),fixture_bytes=len(data),dpr=result['dpr'])))
        if ocr:
            dest=Path(d)/'annotated.pdf';out=dest.read_bytes()
            assert fixture.read_bytes()==data,'source scan changed'
            norm=lambda s:' '.join(s.split())
            for n in (0,1):assert render(out,n)[2]==render(data,n)[2],f'page {n+1} pixels changed'
            rows=json.loads(subprocess.check_output(['node',ROOT/'tests/m2/read-pages.mjs',dest]).decode().strip().splitlines()[-1])
            page_text=lambda f,n:norm(subprocess.check_output(['pdftotext','-f',str(n),'-l',str(n),f,'-']).decode())
            # Source: the scan has no text layer; the native page has its own text exactly once.
            assert page_text(fixture,1)=='' and page_text(fixture,2)==NATIVE
            # Copy: OCR text only on the scan page (once); the native page gets no second copy.
            for who,got in (('PDF.js',[norm(r['text']) for r in rows]),('Poppler',[page_text(dest,1),page_text(dest,2)])):
                assert len(got)==2,(who,got)
                assert got[0].count(SENTENCES[ocr])==1,f'{who} page 1: {got[0]!r}'
                assert got[1]==NATIVE,f'{who} native page changed or duplicated: {got[1]!r}'
            hits=search_hits(dest,SENTENCES[ocr],1)
            assert hits==[1,1], f'PDF.js/Poppler find on saved GUI output: hits={hits} pages={[r["text"] for r in rows]!r}'
            assert search_hits(dest,NATIVE,2)[1]==1 and search_hits(dest,NATIVE,1)[1]==0,'Poppler: native phrase belongs to page 2 only'
            print('OCR_TRIAL '+json.dumps(dict(lang=ocr,ms=result['ms'],fixture_bytes=len(data),out_bytes=len(out),pss_kib=max((s['pss_kib'] for s in samples),default=None))))
            sys.exit(0)
        if redact:
            path=Path(d)/'annotated.pdf'
            out=path.read_bytes();assert not out.startswith(data) and out.count(b'startxref')==1 and b'/Font' not in out
            if os.getenv('IG_INTEROP')=='1':
                assert not subprocess.check_output(['pdftotext',path,'-']).strip()
                rows=json.loads(subprocess.check_output(['node',ROOT/'tests/m2/read-pages.mjs',path]).decode().strip().splitlines()[-1])
                assert len(rows)==3 and all(not x['text'] for x in rows)
            if save_trial:print('REDACT_TRIAL '+json.dumps(dict(ms=result['ms'],fixture_bytes=len(data),out_bytes=len(out),pss_kib=max(s['pss_kib'] for s in samples))))
            print('PASS: explicit mask, confirmation, image-only export on rotated page')
            sys.exit(0)
        if forms:
            path=Path(d)/'annotated.pdf'
            assert path.is_file() and path.read_bytes()!=data
            if os.getenv('IG_INTEROP')=='1':
                rows=json.loads(subprocess.check_output(['node',ROOT/'tests/m2/read-form.mjs',path]).decode().strip().splitlines()[-1])
                assert rows==[{'name':'Owner','value':'Halo é'}],rows
                subprocess.run(['pdftoppm','-scale-to','80','-singlefile',path,Path(d)/'form'],check=True)
            print('PASS: desktop created populated PDF form')
            sys.exit(0)
        if pages=='compress':
            sys.path.insert(0,str(ROOT/'tests/m5'));from test_compress import fidelity
            out=(Path(d)/'annotated.pdf').read_bytes();assert len(out)<len(data);fidelity(data,out)
            print('COMPRESS_TRIAL '+json.dumps(dict(ms=result['ms'],input=len(data),output=len(out),pss_kib=max((s['pss_kib'] for s in samples),default=None))))
            sys.exit(0)
        if pages:
            if pages=='split':
                [folder]=Path(d).glob('Split-*');files=sorted(folder.glob('*.pdf'));expected=[['Leaf'],['leaf','']]
            else:
                files=[Path(d)/'annotated.pdf']
                expected=[['','Leaf','leaf']] if pages=='reorder' else [['Leaf','leaf','','Part','leaf','']]
            if pages=='merge':assert extra.read_bytes()==second
            assert len(files)==len(expected)
            for path,prefixes in zip(files,expected):
                assert path.is_file() and path.read_bytes()!=data
                if os.getenv('IG_INTEROP')=='1':
                    result=json.loads(subprocess.check_output(['node',ROOT/'tests/m2/read-pages.mjs',path]).decode().strip().splitlines()[-1])
                    assert [x['text'][:4] for x in result]==prefixes,result
                    for i,want in enumerate(prefixes,1):
                        text=subprocess.check_output(['pdftotext','-f',str(i),'-l',str(i),path,'-']).decode().strip()
                        assert text[:4]==want
            print('PASS: desktop',pages,'verified new PDFs, unchanged sources')
            sys.exit(0)
        if not bench:
            copy=(Path(d)/'annotated.pdf').read_bytes()
            if not copy.startswith(data) or len(copy)==len(data): raise RuntimeError('annotated copy lost original bytes')
            if os.getenv('IG_INTEROP')=='1':
                subprocess.run([sys.executable,ROOT/'tests/m2/g2/desktop_copy.py',Path(d)/'annotated.pdf'],check=True)
        if save_trial:
            around=[s['pss_kib'] for s in samples if result['saveStart']-50<=s['unix_ms']<=result['saveEnd']+50]
            record=dict(ms=result['saveMs'],peak_process_tree_pss_kib=max(s['pss_kib'] for s in samples),
                near_save_pss_kib=max(around,default=None),observed_writer=any('ig-write' in s['roles'] for s in samples),
                added_bytes=len(copy)-len(data),fixture_bytes=len(data),fixture_sha256=hashlib.sha256(data).hexdigest(),dpr=result['dpr'])
            print('SAVE_TRIAL '+json.dumps(record))
        result.update(samples=samples,fixture_sha256=hashlib.sha256(data).hexdigest(),fixture_bytes=len(data))
        if bench:
            time.sleep(.25)
            seen={pid for sample in samples for pid in sample['members']}
            alive={pid:pss(pid)['pss_kib'] for pid in seen if (Path('/proc')/str(pid)).exists()}
            result['after_exit_remaining_pids_pss_kib']=alive
            result['origin']={
                'kind':'github-actions' if os.getenv('GITHUB_ACTIONS')=='true' else 'local',
                'arch':platform.machine(),'os':platform.freedesktop_os_release()['PRETTY_NAME'],
                'kernel':platform.release(),'cpu':next(s.split(':',1)[1].strip() for s in Path('/proc/cpuinfo').read_text().splitlines() if s.startswith('model name')),
                'ram':next(s for s in Path('/proc/meminfo').read_text().splitlines() if s.startswith('MemTotal:')),
                'commit':subprocess.check_output(['git','rev-parse','HEAD'],cwd=ROOT,text=True).strip(),
                'binary_sha256':hashlib.sha256(binary.read_bytes()).hexdigest(),
            }
            path=Path(sys.argv[sys.argv.index('--bench')+1]);path.write_text(json.dumps(result)+'\n')
        print('PASS: actual desktop open, search, rotated hit, zoom, thumbnails, unchanged source')
    finally:
        if p.poll() is None:p.kill();p.wait()
