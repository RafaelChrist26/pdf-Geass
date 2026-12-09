"""Run in Xvfb at 1280x900x24. One new GUI process and new destination per trial."""
import hashlib,json,os,platform,subprocess,sys,time
from pathlib import Path
root=Path(__file__).resolve().parents[1]
binary=root/'src-tauri/target/release/immergreen-pdf'
result=dict(kind='local' if not os.environ.get('GITHUB_ACTIONS') else 'github-actions',machine=platform.machine(),os=platform.freedesktop_os_release()['PRETTY_NAME'],
    cpu=next(s.split(':',1)[1].strip() for s in Path('/proc/cpuinfo').read_text().splitlines() if s.startswith('model name')),kernel=platform.release(),
    memory=Path('/proc/meminfo').read_text().splitlines()[0],commit=subprocess.check_output(['git','rev-parse','HEAD'],cwd=root,text=True).strip(),
    binary_sha256=hashlib.sha256(binary.read_bytes()).hexdigest(),runs=[])
for i in range(30):
    p=subprocess.run([sys.executable,root/'scripts/desktop.py','--save-trial'],capture_output=True,text=True)
    if p.returncode:raise SystemExit(p.stderr+'\n'+p.stdout)
    trial=json.loads(next(s[11:] for s in p.stdout.splitlines() if s.startswith('SAVE_TRIAL ')))
    result['runs'].append(trial)
    Path(sys.argv[1]).write_text(json.dumps(result,indent=2)+'\n')
print('30 complete saves, reread, sync, publish; integrity checked after failing retry')
