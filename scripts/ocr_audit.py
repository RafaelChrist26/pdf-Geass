"""Allow only reviewed components in the separately staged OCR runtime."""
from pathlib import Path
import hashlib, json, re, subprocess, shlex, sys

REVIEWED={'tesseract':'Apache-2.0','leptonica':'BSD-2-Clause + permissive notices',
          'eng.traineddata':'Apache-2.0','ind.traineddata':'Apache-2.0',
          'libc++.a':'Apache-2.0 WITH LLVM-exception','libc++abi.a':'Apache-2.0 WITH LLVM-exception',
          'libunwind.a':'Apache-2.0 WITH LLVM-exception','libc.a':'MIT + musl COPYRIGHT',
          'crt1.o':'MIT + musl COPYRIGHT','libcompiler_rt.a':'MIT + compiler-rt notices'}
def check_components(items):
    for name,lic in items.items():
        if name not in REVIEWED or REVIEWED[name]!=lic:
            raise ValueError(f'Unreviewed OCR component/license: {name}: {lic}')

def verify_tree(root,recorded):
    actual={}
    for f in root.rglob('*'):
        if f.is_symlink():raise ValueError('Link in OCR staging tree: '+str(f))
        if f.is_file() and f!=root/'audit.json':
            actual[f.relative_to(root).as_posix()]=hashlib.sha256(f.read_bytes()).hexdigest()
    if not recorded or actual!=recorded:raise ValueError('OCR staging inventory/checksum drift')

def pe_imports(path):
    """Lower-case DLL names a PE file imports (normal and delay-load tables)."""
    d=Path(path).read_bytes();u=lambda o,n:int.from_bytes(d[o:o+n],'little')
    pe=u(0x3c,4)
    if d[pe:pe+4]!=b'PE\0\0':raise ValueError('Not a PE file: '+str(path))
    count,size=u(pe+6,2),u(pe+20,2);opt=pe+24;dirs=opt+(112 if u(opt,2)==0x20b else 96)
    secs=[(u(s+12,4),u(s+8,4),u(s+20,4)) for s in (opt+size+40*i for i in range(count))]
    def off(rva):
        for va,vs,raw in secs:
            if va<=rva<va+max(vs,1):return raw+rva-va
        raise ValueError('RVA outside sections')
    names=set()
    for index,step,name in ((1,20,12),(13,32,4)):
        rva=u(dirs+8*index,4)
        if not rva:continue
        at=off(rva)
        while any(d[at:at+step]):
            n=off(u(at+name,4));names.add(d[n:d.index(b'\0',n)].decode('ascii').lower());at+=step
    return names

# The wrapper imports only operating-system DLLs. Exact set, recorded from CI evidence (see docs/recon.md).
WRAPPER_IMPORTS={'api-ms-win-core-synch-l1-2-0.dll','api-ms-win-core-winrt-l1-1-0.dll','api-ms-win-crt-heap-l1-1-0.dll',
 'api-ms-win-crt-locale-l1-1-0.dll','api-ms-win-crt-math-l1-1-0.dll','api-ms-win-crt-runtime-l1-1-0.dll',
 'api-ms-win-crt-stdio-l1-1-0.dll','api-ms-win-crt-string-l1-1-0.dll','combase.dll','kernel32.dll','ntdll.dll',
 'oleaut32.dll','vcruntime140.dll'}

def windows_runtime(root):
    # Windows OCR is the operating system's engine (Windows.Media.Ocr). The runtime carries only our
    # thin wrapper at ocr/ig-ocr.exe; no Tesseract, model, traineddata or third-party OCR payload.
    allowed={'ig-worker.exe','ig-write.exe','ig-pages.exe','ig-pixels.exe','ig-media.exe','ig-layer.exe','pdfium.dll','license.pdfium'}
    for f in root.rglob('*'):
        rel=f.relative_to(root).as_posix().lower();parts=rel.split('/')
        if f.is_symlink():raise ValueError(f'Unexpected Windows runtime link: {f}')
        if rel=='ocr' and f.is_dir():continue
        if rel=='ocr/ig-ocr.exe' and f.is_file():
            if WRAPPER_IMPORTS is not None and pe_imports(f)!=WRAPPER_IMPORTS:raise ValueError('OCR wrapper imports drifted: '+str(sorted(pe_imports(f))))
            continue
        if parts[0] in ('licenses','notices'):
            if f.is_dir():continue
            if f.suffix.lower() not in ('.exe','.dll','.traineddata','.lib','.a'):
                with f.open('rb') as stream:
                    if stream.read(2)!=b'MZ':continue
        elif len(parts)==1 and parts[0] in allowed and f.is_file():continue
        raise ValueError(f'Unexpected Windows runtime artifact: {f}')

def audit_linux(exe,log,build,prefix,cache):
    lines=[s for s in log.splitlines() if s.startswith('ld.lld ') and 'ig-ocr' in s]
    if len(lines)!=1:raise ValueError('Missing unique final OCR linker invocation')
    args=shlex.split(lines[0]);seen={}
    for a in args:
        if a.startswith(('-l','@','-L')) or '.so' in a:raise ValueError('Unresolved library: '+a)
        if not a.endswith(('.a','.o')):continue
        p=Path(a);p=(build/p).resolve()
        if p.name=='libtesseract.a' and p.is_relative_to(build):name='tesseract'
        elif p.name=='libleptonica.a' and p.is_relative_to(prefix):name='leptonica'
        elif p.name=='ocr.cpp.o' and p.is_relative_to(build):continue
        elif p.is_relative_to(cache) and p.name in REVIEWED:name=p.name
        else:raise ValueError('Unknown OCR link input: '+a)
        seen[name]=REVIEWED[name]
    if not {'leptonica','tesseract','libc.a','crt1.o','libc++.a'}<=seen.keys():raise ValueError('Incomplete static link evidence')
    if 'NEEDED' in subprocess.check_output(['readelf','-d',exe],text=True) or 'INTERP' in subprocess.check_output(['readelf','-l',exe],text=True):
        raise ValueError('Dynamic library/interpreter in static OCR')
    check_components(seen);return seen

def map_symbols(lines,record=None):
    table=None; rows=[]; known={}; public=False; malformed=[]
    for n,line in enumerate(lines,1):
        s=line.strip()
        if re.fullmatch(r'Address\s+Publics by Value\s+Rva\+Base\s+Lib:Object',s):
            table='public';public=True;continue
        if s=='Static symbols':table='static';continue
        if re.fullmatch(r'entry point at\s+[0-9a-fA-F]+:[0-9a-fA-F]+',s):table=None;continue
        if not s:continue
        if not table:
            if re.match(r'^[0-9A-Fa-f]{4}:',s) and (public or not re.fullmatch(r'\S+\s+[0-9A-Fa-f]+H\s+\S+\s+\S+',s)):
                malformed.append(f'Unexpected MAP address outside symbol table at {n}: {s}')
            continue
        m=re.fullmatch(r'([0-9a-fA-F]{4}:[0-9a-fA-F]+)\s+(\S+)\s+([0-9a-fA-F]{8,16})(?:\s+(.*))?',s)
        if not m:
            malformed.append(f'Malformed MAP {table} row {n}: {s}');continue
        addr,sym,rva,tail=m.groups(); fields=(tail or '').split()
        while fields and fields[0] in ('f','i'):fields.pop(0)
        origin=' '.join(fields);key=(addr.lower(),sym,rva.lower())
        if re.fullmatch(r'(?:[\w.\-]+:)?[\w.$@?\-]+\.(?:obj|dll)',origin,re.I):known.setdefault(key,set()).add(origin.lower())
        rows.append(dict(table=table,line=n,address=addr,symbol=sym,rva=rva,raw_origin=origin,key=key))
    if not public or not rows:raise ValueError('Missing MAP publics')
    unresolved=[]
    for row in rows:
        candidates=known.get(row.pop('key'),set());raw=row['raw_origin'].lower()
        if raw in candidates:row['origin']=raw
        elif raw in ('','*') and len(candidates)==1:row['origin']=next(iter(candidates))
        else:
            row['origin']=None
            unresolved.append(f"line {row['line']} {row['address']} {row['symbol']} {row['rva']} {raw!r}")
    if record:record(rows)
    if malformed:raise ValueError('; '.join(malformed[:12]))
    if unresolved:raise ValueError(f'Unattributed object: {len(unresolved)} row(s); '+ '; '.join(unresolved[:12]))
    return rows

def audit_windows(exe,mapfile):
    report=Path(__file__).resolve().parents[1]/'.cache/ocr'; raw=mapfile.read_bytes()
    (report/'final-link.map').write_bytes(raw)
    proof=report/'object-symbols.jsonl'
    def record(rows):
        proof.write_bytes(b''.join((json.dumps(row)+'\n').encode() for row in rows))
        counts={}
        for row in rows:
            origin=row['origin'] or '(unresolved)';counts[origin]=counts.get(origin,0)+1
        print(f'MAP sha256={hashlib.sha256(raw).hexdigest()} rows={len(rows)} objects={len(counts)} unresolved={counts.get("(unresolved)",0)}',flush=True)
    rows=map_symbols(raw.decode('ascii',errors='strict').splitlines(),record)
    modules={row['origin'] for row in rows}
    archives={s.rsplit(':',1)[0].lower() for s in modules if ':' in s}
    platform={'msvcprt','msvcrt','vcruntime','ucrt','oldnames','kernel32','ws2_32','advapi32','user32','shell32','uuid','legacy_stdio_definitions'}
    mandatory={'tesseract55','leptonica-1.85.0'}
    if not mandatory<=archives or archives-platform-mandatory:raise ValueError(f'Unexpected MSVC static inputs: {sorted(archives)}')
    for s in modules:
        if ':' not in s and s.lower() not in ('ocr.obj','<absolute>') and not s.lower().endswith('.dll'):
            raise ValueError('Unattributed object: '+s)
    pe=subprocess.check_output(['objdump','-p',exe],text=True)
    imports={s.lower() for s in re.findall(r'DLL Name:\s*(\S+)',pe,re.I)}
    if not imports:raise ValueError('Missing PE import evidence')
    for dll in imports:
        if dll not in {'kernel32.dll','ws2_32.dll','advapi32.dll','user32.dll','msvcp140.dll','vcruntime140.dll','vcruntime140_1.dll'} and not re.fullmatch(r'api-ms-win-crt-[a-z0-9-]+\.dll',dll):
            raise ValueError('Unexpected DLL: '+dll)
    dangling={s.rsplit(':',1)[-1] for s in modules if s.endswith('.dll')}-imports
    if dangling:raise ValueError(f'MAP DLL absent from PE imports: {sorted(dangling)}')
    return {'static_inputs':sorted(archives),'platform_imports':sorted(imports),'map_sha256':hashlib.sha256(raw).hexdigest(),
            'symbol_count':len(rows),'object_count':len(modules),'attribution_sha256':hashlib.sha256(proof.read_bytes()).hexdigest()}

if __name__=='__main__':
    if sys.argv[1]=='--windows-runtime':
        windows_runtime(Path(sys.argv[2]));print('Windows runtime inventory: system-OCR wrapper only, no third-party OCR payload');sys.exit(0)
    if sys.argv[1]=='--imports':
        print(sorted(pe_imports(sys.argv[2])));sys.exit(0)
    runtime=Path(sys.argv[1]);reference=Path(sys.argv[2])
    manifest=json.loads(reference.read_bytes())
    if (runtime/'audit.json').read_bytes()!=reference.read_bytes():raise SystemExit('OCR build receipt mismatch')
    check_components(manifest['licenses'])
    verify_tree(runtime,manifest['artifacts'])
    print('Verified OCR inventory:',len(manifest['artifacts']),'files + audit receipt')
