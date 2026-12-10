"""Compare staged vs actually installed resources. Do not certify legal rights."""
import hashlib,json,sys
from pathlib import Path
def manifest(root):
    files={}
    for p in sorted(root.rglob('*')):
        if p.is_symlink():raise ValueError('Symlink requires review: '+p.relative_to(root).as_posix())
        if p.is_file():
            with p.open('rb') as f:files[p.relative_to(root).as_posix()]=hashlib.file_digest(f,'sha256').hexdigest()
    return files
def verify(stage,installed):
    left,right=manifest(stage),manifest(installed)
    if not left or left!=right:
        bad=sorted(k for k in left.keys()|right.keys() if left.get(k)!=right.get(k))
        raise ValueError('Installed resources differ: '+str(bad[:12]))
    return right
if __name__=='__main__':
    stage,installed,root=map(Path,sys.argv[1:]);resources=verify(stage,installed)
    catalog=json.loads((installed/'notices/offline.json').read_text(encoding='utf-8'))
    for name,h in catalog['files'].items():
        if resources.get(name)!=h or h not in catalog['texts']:raise ValueError('Offline notice mismatch: '+name)
    if sys.platform=='win32':
        for n in ['LICENSE.txt','NOTICE.txt']:
            if 'notices/product/webview2-sdk-1.0.3800.47/'+n not in catalog['files']:raise ValueError('No Microsoft '+n)
    all_files=manifest(root);other={k:v for k,v in all_files.items() if not (root/k).is_relative_to(installed)}
    if sys.platform=='win32' and {k.lower() for k in other if k.lower().endswith(('.exe','.dll'))}!={'immergreen-pdf.exe','uninstall.exe'}:raise ValueError('Unexpected installed Windows binaries')
    print('PACKAGE_INVENTORY',json.dumps(dict(resources=len(resources),all_files=len(all_files),notices=len(catalog['files']),other=other,tree_sha256=hashlib.sha256(json.dumps(all_files,sort_keys=True).encode()).hexdigest()),sort_keys=True))
