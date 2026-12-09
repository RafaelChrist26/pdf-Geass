"""Inventory the locked Rust graph and shipped JS, preserving upstream notices."""
import json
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
    rows.append(dict(component=kind+'/'+name,version=ver,license=license,source=source,notices=copied))
for p in meta['packages']:
    if p['source']:
        record('rust',p['name'],p['version'],p['license'],p['repository'] or p['source'],Path(p['manifest_path']).parent)
for name in ['react','react-dom','scheduler','@tauri-apps/api']:
    path=root/'node_modules'/name
    p=json.loads((path/'package.json').read_text())
    record('npm',name,p['version'],p['license'],'https://www.npmjs.com/package/'+name,path)
(out/'inventory.json').write_text(json.dumps(rows,indent=2)+'\n')
print(f'Collected {len(rows)} inventory entries for {host} (includes build dependencies)')
