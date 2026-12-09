"""Pinned real documents, local-only. Never add the corpus or candidates to git."""
import hashlib,json,os,platform,subprocess,sys,time
from pathlib import Path
root=Path(__file__).resolve().parents[1];sys.path.insert(0,str(root/'tests/m5'))
from test_compress import fidelity,job
rows=[]
for kind,name,url,sha in json.loads((root/'tests/m5/corpus.json').read_text()):
    path=root/'.cache/corpus'/name; data=path.read_bytes()
    if hashlib.sha256(data).hexdigest()!=sha:raise ValueError('Source drift: '+url)
    start=time.monotonic();r=job('compress',[data]);ms=round(1000*(time.monotonic()-start),1)
    if r.returncode:
        if b'tidak lebih kecil' not in r.stderr or r.stdout:raise RuntimeError(r.stderr)
    else:fidelity(data,r.stdout)
    assert path.read_bytes()==data
    row=dict(kind=kind,file=name,sha256=sha,input=len(data),published=len(r.stdout) or None,
        ratio=(len(r.stdout)/len(data) if r.stdout else None),ms=ms)
    rows.append(row);print(row,flush=True)
Path(sys.argv[1]).write_text(json.dumps(dict(os=platform.freedesktop_os_release()['PRETTY_NAME'],arch=platform.machine(),
    kernel=platform.release(),cpu=next(l.split(':',1)[1].strip() for l in Path('/proc/cpuinfo').read_text().splitlines() if l.startswith('model name')),rows=rows),indent=2)+'\n')
