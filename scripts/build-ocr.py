"""Build only the RGB OCR worker; audit exact linked inputs BEFORE copying to runtime."""
import hashlib,json,os,platform,re,shutil,subprocess,sys,tarfile,tempfile,urllib.request
from pathlib import Path
from ocr_audit import REVIEWED,check_components,audit_linux,audit_windows

root=Path(__file__).resolve().parents[1];cache=root/'.cache/ocr';cache.mkdir(parents=True,exist_ok=True)
win=os.name=='nt'
imports_only = win and sys.argv[1:]==['--inspect-imports-only']
if win and not imports_only:raise SystemExit('OCR Windows: ditunda; unresolved final-link MAP. Do not stage or bundle.')
jobs=os.getenv('IG_OCR_JOBS','2')
if platform.machine().lower() not in ('x86_64','amd64') or platform.system() not in ('Windows','Linux'):raise SystemExit('OCR: x64 Linux/Windows only')
pin='87416418657359cb625c412a48b6e1d6d41c29bd'
def digest(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def get(file,url,sha):
    p=cache/file;p.parent.mkdir(exist_ok=True,parents=True)
    if not p.exists():
        with urllib.request.urlopen(url,timeout=90) as r,p.with_suffix('.download').open('wb') as f:shutil.copyfileobj(r,f)
        p.with_suffix('.download').replace(p)
    if digest(p)!=sha:raise ValueError(f'Checksum mismatch: {file}')
    return p
def extract(arc,parent):
    parent.mkdir()
    with tarfile.open(arc) as tar:tar.extractall(parent,filter='data')
    (src,)=parent.iterdir();return src
def run(*args):subprocess.run([str(a) for a in args],check=True)
def off(keys):return ['-D'+k+'=OFF' for k in keys.split()]
def strip_data(path,pattern,replacement,n):
    s,count=re.subn(pattern,replacement,path.read_text(),flags=re.S)
    if count!=n:raise ValueError('Unexpected upstream asset layout: '+str(path))
    path.write_text(s)
sources={'tesseract':get('tess.tgz','https://codeload.github.com/tesseract-ocr/tesseract/tar.gz/refs/tags/5.5.1','a7a3f2a7420cb6a6a94d80c24163e183cf1d2f1bed2df3bbc397c81808a57237'),
 'leptonica':get('lept.tgz','https://codeload.github.com/DanBloomberg/leptonica/tar.gz/refs/tags/1.85.0','c01376bce0379d4ea4bc2ec5d5cbddaa49e2f06f88242619ab8c059e21adf233')}
model={}
for file,sha in [('eng.traineddata','7d4322bd2a7749724879683fc3912cb542f19906c83bcc1a52132556427170b2'),('ind.traineddata','69786901da87ab8766c1ea7fbb10b28f2110c14da3f6c8f2735df131fba95d88'),('LICENSE','cfc7749b96f63bd31c3c42b5c471bf756814053e847c10f3eb003417bc523d30')]:
    if imports_only:break
    model[file]=get('models/'+file,'https://raw.githubusercontent.com/tesseract-ocr/tessdata_fast/'+pin+'/'+file,sha)
target=root/'src-tauri/runtime/ocr'
with tempfile.TemporaryDirectory(prefix='build-',dir=cache) as tmp:
    tmp=Path(tmp);prefix=tmp/'prefix';build=tmp/'engine';out=tmp/'out';out.mkdir();licenses=out/'licenses';licenses.mkdir()
    tess=extract(sources['tesseract'],tmp/'t');lept=extract(sources['leptonica'],tmp/'l')
    strip_data(lept/'src/bmfdata.h',r'(static const char\s+fontdata_\d+\[\] =).*?;',r'\1 ""; /* no bundled bitmap font */',9)
    strip_data(tess/'src/api/pdf_ttf.h',r'(static const uint8_t pdf_ttf\[\] = )\{.*?\};',r'\1{0}; /* PDF renderer not used */',1)
    # Upstream forces /openmp:experimental and VCOMP in its MSVC x86 SIMD
    # branch even with OPENMP_BUILD=OFF. Select its generic scalar branch.
    if win:
        arch='CMAKE_SYSTEM_PROCESSOR MATCHES "x86|x86_64|AMD64|amd64|i386|i686"'
        strip_data(tess/'CMakeLists.txt',r'(?m)^if\('+re.escape(arch)+r'\)$','if(FALSE)',1)
        strip_data(tess/'CMakeLists.txt',r'(?m)^endif\('+re.escape(arch)+r'\)$','endif()',1)
    shutil.copy2(root/'native/ocr.cpp',tess/'ocr.cpp')
    with (tess/'CMakeLists.txt').open('a') as f:f.write("""
add_executable(ig-ocr ocr.cpp)
target_link_libraries(ig-ocr PRIVATE libtesseract)
target_include_directories(ig-ocr PRIVATE "${CMAKE_CURRENT_BINARY_DIR}/include")
if(MSVC)
  target_link_options(ig-ocr PRIVATE /OPT:REF)
else()
  target_link_options(ig-ocr PRIVATE -static -v)
endif()
""")
    flags=['-DCMAKE_POLICY_VERSION_MINIMUM=3.10','-DCMAKE_BUILD_TYPE=Release','-DCMAKE_DISABLE_FIND_PACKAGE_PkgConfig=TRUE',
        '-DCMAKE_FIND_USE_PACKAGE_REGISTRY=FALSE','-DCMAKE_FIND_USE_SYSTEM_PACKAGE_REGISTRY=FALSE',*off('BUILD_SHARED_LIBS SW_BUILD')]
    if win:flags+=['-G','Visual Studio 17 2022','-A','x64','-DCMAKE_MSVC_RUNTIME_LIBRARY=MultiThreadedDLL']
    else:
        zarc=get('zig.txz','https://ziglang.org/download/0.14.1/zig-x86_64-linux-0.14.1.tar.xz','24aeeec8af16c381934a6cd7d95c807a8cb2cf7df9fa40d359aa884195c4716c')
        z=extract(zarc,tmp/'tool');zig=z/'zig';zcache=tmp/'zig-cache';os.environ['ZIG_GLOBAL_CACHE_DIR']=str(zcache)
        flags+=['-G','Ninja','-DCMAKE_LINK_DEPENDS_USE_LINKER=FALSE',f'-DCMAKE_C_COMPILER={zig};cc;-target;x86_64-linux-musl',f'-DCMAKE_CXX_COMPILER={zig};c++;-target;x86_64-linux-musl',
            '-DHAVE_AVX512F=OFF','-DHAVE_AVX2=OFF','-DHAVE_AVX=OFF','-DHAVE_FMA=OFF','-DHAVE_SSE4_1=OFF','-DCMAKE_C_FLAGS_RELEASE=-O2 -DNDEBUG -ffunction-sections -fdata-sections','-DCMAKE_CXX_FLAGS_RELEASE=-O2 -DNDEBUG -ffunction-sections -fdata-sections']
        for name,file in [('zig','LICENSE'),('musl','lib/libc/musl/COPYRIGHT'),('libcxx','lib/libcxx/LICENSE.TXT'),('libcxxabi','lib/libcxxabi/LICENSE.TXT'),('libunwind','lib/libunwind/LICENSE.TXT')]:
            shutil.copy2(z/file,licenses/(name+'.txt'))
    run('cmake','-S',lept,'-B',tmp/'lept',*flags,'-DCMAKE_INSTALL_PREFIX='+str(prefix),*off('BUILD_PROG ENABLE_ZLIB ENABLE_PNG ENABLE_GIF ENABLE_JPEG ENABLE_TIFF ENABLE_WEBP ENABLE_OPENJPEG'))
    run('cmake','--build',tmp/'lept','--config','Release','--parallel',jobs)
    run('cmake','--install',tmp/'lept','--config','Release')
    run('cmake','-S',tess,'-B',build,*flags,'-DLeptonica_DIR='+str(prefix/'lib/cmake/leptonica'),
        '-DDISABLE_TIFF=ON','-DDISABLE_ARCHIVE=ON','-DDISABLE_CURL=ON','-DDISABLED_LEGACY_ENGINE=ON','-DGRAPHICS_DISABLED=ON',
        *off('OPENMP_BUILD ENABLE_NATIVE BUILD_TRAINING_TOOLS BUILD_TESTS USE_SYSTEM_ICU INSTALL_CONFIGS'))
    logfile=cache/'engine-link.log'
    with logfile.open('w') as f:
        result=subprocess.run(['cmake','--build',str(build),'--config','Release','--target','ig-ocr','--parallel',jobs,'--verbose'],stdout=f,stderr=subprocess.STDOUT)
    log=logfile.read_text(errors='replace')
    if result.returncode:raise RuntimeError(log[-8000:])
    name='ig-ocr'+('.exe' if win else '');(exe,)=build.rglob(name)
    if win:
        # Diagnostic build cannot reach publication, even with a clean import table.
        assert imports_only
        res=subprocess.check_output([os.environ['IG_DUMPBIN'],'/nologo','/dependents',exe],text=True)
        dlls=sorted(set(re.findall(r'(?im)^\s*([\w.-]+\.dll)\s*$',res)))
        if not dlls:raise ValueError('No parseable import evidence')
        print('OCR_IMPORTS_ONLY',json.dumps(dict(sha256=digest(exe),dlls=dlls)),flush=True)
        raise SystemExit('Static provenance not established. No staging or Windows OCR.')
    else:evidence=audit_linux(exe,log,build,prefix,zcache)
    components={k:REVIEWED[k] for k in ('tesseract','leptonica','eng.traineddata','ind.traineddata')};check_components(components)
    shutil.copy2(tess/'LICENSE',licenses/'tesseract.txt');shutil.copy2(lept/'leptonica-license.txt',licenses/'leptonica.txt')
    shutil.copy2(model['LICENSE'],licenses/'traineddata.txt')
    # Preserve per-file notices as well as the project licenses.
    notices=set()
    for p in (lept/'src').glob('*'):
        if p.suffix in ('.c','.h'):
            s=p.read_text(errors='replace');m=re.match(r'\s*(/\*.*?\*/)',s,re.S)
            if m and 'opyright' in m[1]:notices.add(m[1])
    (licenses/'leptonica-source-notices.txt').write_text('\n\n'.join(sorted(notices)),encoding='utf8')
    (out/'models').mkdir()
    for f in ('eng.traineddata','ind.traineddata'):shutil.copy2(model[f],out/'models'/f)
    shutil.copy2(exe,out/name)
    (out/'audit.json').write_text(json.dumps(dict(sources={k:digest(v) for k,v in sources.items()},licenses=components,linked=evidence,
        artifacts={f.relative_to(out).as_posix():digest(f) for f in out.rglob('*') if f.is_file()}),indent=2)+'\n')
    if target.exists():shutil.rmtree(target)
    shutil.copytree(out,target)
    shutil.copy2(target/'audit.json',cache/'audited.json')
    print('AUDITED OCR:',name,digest(exe),evidence,flush=True)
