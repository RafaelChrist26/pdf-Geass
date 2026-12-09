"""Linux GUI benchmark. Run inside xvfb-run with IG_RUNTIME and IG_INTEROP=1."""
import hashlib,json,os,platform,statistics,subprocess,sys
from pathlib import Path
root=Path(__file__).resolve().parents[1]
rows=[]
for i in range(10):
    for op in ('ocr-eng','ocr-ind','redact'):
        s=subprocess.check_output([sys.executable,root/'scripts/desktop.py','--'+op,'--save-trial'],text=True)
        row=json.loads(next(line.split(' ',1)[1] for line in s.splitlines() if line.startswith(('OCR_TRIAL ','REDACT_TRIAL '))))
        rows.append(dict(op=op,trial=i+1,**row))
exe=Path(os.getenv('IG_DESKTOP_BINARY',root/'src-tauri/target/release/immergreen-pdf'))
doc=dict(os=platform.freedesktop_os_release()['PRETTY_NAME'],arch=platform.machine(),kernel=platform.release(),
    cpu=next(l.split(':',1)[1].strip() for l in Path('/proc/cpuinfo').read_text().splitlines() if l.startswith('model name')),
    binary_sha256=hashlib.sha256(exe.read_bytes()).hexdigest(),method='Click to published destination; process-tree PSS periodically sampled from open through exit, not exact high-water mark.',rows=rows)
Path(sys.argv[1]).write_text(json.dumps(doc,indent=2)+'\n')
for op in ('ocr-eng','ocr-ind','redact'):
    sub=[r for r in rows if r['op']==op];times=sorted(r['ms'] for r in sub)
    print(op,'median ms',statistics.median(times),'p95 nearest-rank ms',times[-1],'peak sampled MiB',max(r['pss_kib'] for r in sub)/1024)
