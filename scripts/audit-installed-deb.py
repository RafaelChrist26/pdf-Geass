"""GitHub-hosted Ubuntu only: install our newly built test DEB and compare owned files.
Never invoke sudo on a developer machine, never replace an existing package.
"""
import hashlib,json,os,re,subprocess,sys
from pathlib import Path
def run(*a):return subprocess.check_output(a,text=True).strip()
def digest(p):
    with p.open('rb') as f:return hashlib.file_digest(f,'sha256').hexdigest()
if os.getenv('GITHUB_ACTIONS')!='true' or os.getenv('RUNNER_ENVIRONMENT')!='github-hosted' or os.getenv('RUNNER_OS')!='Linux':raise SystemExit('Refusing installation outside GitHub-hosted Linux')
deb,extracted=map(Path,sys.argv[1:])
name=run('dpkg-deb','-f',deb,'Package')
if name!='immergreen-pdf' or subprocess.run(['dpkg-query','-W',name],capture_output=True).returncode==0:raise SystemExit('Unexpected/pre-existing package')
files={p.relative_to(extracted).as_posix():digest(p) for p in extracted.rglob('*') if p.is_file() and not p.is_symlink()}
try:
    subprocess.run(['sudo','dpkg','-i',deb],check=True)
    if run('dpkg-query','-W','-f=${Status}',name)!='install ok installed':raise ValueError('Install not confirmed')
    owned={p.relative_to('/').as_posix():digest(p) for f in run('dpkg-query','-L',name).splitlines() if (p:=Path(f)).is_file() and not p.is_symlink()}
    if owned!=files:raise ValueError('Installed DEB file hashes differ from payload')
    native={}
    for rel in owned:
        p=Path('/')/rel
        with p.open('rb') as f:elf=f.read(4)==b'\x7fELF'
        if elf:native[rel]=re.findall(r'\(NEEDED\).*?\[(.*?)\]',run('readelf','-d',p))
    print('INSTALLED_DEB',json.dumps(dict(files=len(owned),needed=native),sort_keys=True))
    env=dict(os.environ,IG_DESKTOP_BINARY='/usr/bin/immergreen-pdf',IG_RUNTIME=str(next((Path('/')/s).parent for s in owned if s.endswith('/runtime/ig-worker'))))
    subprocess.run([sys.executable,'-m','unittest','discover','-s','tests/m8','-v'],env=env,check=True)
finally:
    if subprocess.run(['dpkg-query','-W',name],capture_output=True).returncode==0:subprocess.run(['sudo','dpkg','--remove',name],check=True)
