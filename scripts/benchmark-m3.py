"""Benchmark actual GUI publication, samples include frame polling; no reader time."""
import hashlib,json,platform,subprocess,sys
from pathlib import Path
root=Path(__file__).resolve().parents[1];binary=root/'src-tauri/target/release/immergreen-pdf'
out=dict(machine=platform.machine(),os=platform.freedesktop_os_release()['PRETTY_NAME'],kernel=platform.release(),
 cpu=next(x.split(':',1)[1].strip() for x in Path('/proc/cpuinfo').read_text().splitlines() if x.startswith('model name')),
 commit=subprocess.check_output(['git','rev-parse','HEAD'],cwd=root,text=True).strip(),binary_sha256=hashlib.sha256(binary.read_bytes()).hexdigest(),runs={})
for op in ('pages','forms','merge','split'):
    samples=[]
    for i in range(10):
        p=subprocess.run([sys.executable,root/'scripts/desktop.py','--'+op,'--save-trial'],text=True,capture_output=True)
        if p.returncode:raise RuntimeError(p.stdout+p.stderr)
        samples.append(json.loads(next(line[9:] for line in p.stdout.splitlines() if line.startswith('M3_TRIAL '))))
    out['runs'][op]=samples
Path(sys.argv[1]).write_text(json.dumps(out,indent=2)+'\n')
