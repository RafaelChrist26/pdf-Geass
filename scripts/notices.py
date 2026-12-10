"""Inventory the locked Rust graph and shipped JS, preserving upstream notices."""
import hashlib,json,sys,tomllib
from pathlib import Path
import shutil
import subprocess
root=Path(__file__).resolve().parents[1]
out=root/'src-tauri/runtime/notices'
out.mkdir(exist_ok=True)
host=next(s.split(': ')[1] for s in subprocess.check_output(['rustc','-vV'],text=True).splitlines() if s.startswith('host: '))
meta=json.loads(subprocess.check_output(['cargo','metadata','--manifest-path',str(root/'src-tauri/Cargo.toml'),'--locked','--format-version','1','--filter-platform',host]))
rows=[]
def record(kind,name,ver,license,source,path):
    dest=out/kind/(name.replace('/','_')+'-'+ver)
    dest.mkdir(parents=True,exist_ok=True)
    copied=[]
    for p in sorted(path.iterdir()):
        if p.name.upper().startswith(('LICENSE','LICENCE','NOTICE','COPYING','UNLICENSE')):
            if p.is_file():shutil.copy2(p,dest/p.name);copied.append(p.name)
            elif p.is_dir():shutil.copytree(p,dest/p.name,dirs_exist_ok=True);copied.append(p.name+'/')
    supplemental={('selectors','0.41.0'):'selectors',('alloc-stdlib','0.2.4'):'alloc-stdlib',('alloc-stdlib','0.3.0'):'alloc-stdlib',('dlopen2','0.8.2'):'dlopen2',('dlopen2_derive','0.4.3'):'dlopen2'}.get((name,ver))
    if supplemental:
        shutil.copy2(root/'docs/licenses/runtime'/(supplemental+'.txt'),dest/'LICENSE.upstream');copied.append('LICENSE.upstream')
    if (name,ver)==('libappindicator-sys','0.10.0'):
        for p in (root/'docs/licenses/runtime/libappindicator-sys').iterdir():shutil.copy2(p,dest/p.name);copied.append(p.name)
    rows.append(dict(component=kind+'/'+name,version=ver,license=license,source=source,notices=copied))
for p in meta['packages']:
    if p['source']:
        record('rust',p['name'],p['version'],p['license'],p['repository'] or p['source'],Path(p['manifest_path']).parent)
for name in ['react','react-dom','scheduler','@tauri-apps/api']:
    path=root/'node_modules'/name
    p=json.loads((path/'package.json').read_text())
    record('npm',name,p['version'],p['license'],'https://www.npmjs.com/package/'+name,path)
locked={(c['name'],c['version']):c for c in tomllib.loads((root/'src-tauri/Cargo.lock').read_text())['package']}
npm=json.loads((root/'package-lock.json').read_text())['packages']
for r in rows:
    kind,name=r['component'].split('/',1)
    if kind=='rust':
        c=locked[(name,r['version'])]
        if c.get('source')=='registry+https://github.com/rust-lang/crates.io-index':
            r.update(source_archive=f"https://static.crates.io/crates/{name}/{name}-{r['version']}.crate",archive_sha256=c['checksum'])
    else:
        c=npm['node_modules/'+name]
        r.update(source_archive=c['resolved'],integrity=c['integrity'])
(out/'inventory.json').write_text(json.dumps(rows,indent=2)+'\n')
# Preserve actual upstream text; an inventory identifier is not a license grant.
special=out/'product';special.mkdir(exist_ok=True)
for name in ['LICENSE','THIRD_PARTY.md']:shutil.copy2(root/name,special/name)
if sys.platform=='win32':shutil.copytree(root/'docs/licenses/webview2-sdk-1.0.3800.47',special/'webview2-sdk-1.0.3800.47',dirs_exist_ok=True)
if sys.platform.startswith('linux'):shutil.copytree(root/'docs/licenses/tauri-gstreamer-0.0.2',special/'tauri-gstreamer-0.0.2',dirs_exist_ok=True)
runtime=out.parent
files={};texts={}
for path in [runtime/'LICENSE.pdfium',*sorted((runtime/'licenses').rglob('*')),*sorted((runtime/'ocr/licenses').rglob('*')),*sorted(out.rglob('*'))]:
    if not path.is_file() or path.name in ('inventory.json','offline.json','graph.json','InstallerNotices.txt'):continue
    raw=path.read_bytes()
    try: content=raw.decode('utf-8-sig')
    except UnicodeDecodeError:content=raw.decode('latin1')
    digest=hashlib.sha256(raw).hexdigest();files[path.relative_to(runtime).as_posix()]=digest;texts[digest]=content
if sys.platform=='win32':
    # Tauri NSIS emits MUI_PAGE_LICENSE for bundle.licenseFile. Preserve the
    # complete texts; grouping identical notices is not a license substitution.
    sections=['Immergreen PDF — offline third-party notices / pemberitahuan lisensi']
    for h,text in texts.items():sections.append('\n'.join(n for n,v in files.items() if v==h)+'\n\n'+text)
    (out/'InstallerNotices.txt').write_text('\n\n'.join(sections),encoding='utf-8-sig',newline='\n')
(out/'offline.json').write_text(json.dumps({'files':files,'texts':texts},ensure_ascii=False),encoding='utf-8')
graph=subprocess.check_output(['cargo','tree','--manifest-path',str(root/'src-tauri/Cargo.toml'),'--locked','--target',host,'-e','normal','--prefix','none','--format','{p}'],text=True)
nodes={tuple(s.split()[:2]) for s in graph.splitlines() if len(s.split())>=2}
runtime_rows=[r for r in rows if r['component'].startswith('npm/') or (r['component'].removeprefix('rust/'),'v'+r['version']) in nodes]
missing=[r['component']+'@'+r['version'] for r in runtime_rows if not r['notices']]
(out/'graph.json').write_text(json.dumps(dict(target=host,normal_candidates=runtime_rows,missing_root_notices=missing),indent=2)+'\n',encoding='utf-8')
print('NORMAL_GRAPH',json.dumps(dict(target=host,candidates=len(runtime_rows),unlocated=[r['component'] for r in runtime_rows if not r.get('source_archive')],declared_mpl=[r['component']+'@'+r['version'] for r in runtime_rows if 'MPL' in (r['license'] or '')])))
print('NOTICE_GAPS (review, not clearance):',json.dumps(missing))
print(f'Collected {len(rows)} inventory entries for {host} (includes build dependencies)')
