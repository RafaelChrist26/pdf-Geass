"""Stage the pinned, non-V8 PDFium distribution and build its companion worker."""
import hashlib
import os
from pathlib import Path
import platform
import shutil
import subprocess
import tarfile
import urllib.request
from prepare_font import prepare

ROOT = Path(__file__).resolve().parents[1]
CACHE = ROOT / '.cache'
OUT = ROOT / 'src-tauri/runtime'
TARGETS = {
    'Linux': ('linux', '36c4e0662cd8189e43a67632dc39ed895ff80d68d51213058f17cc2d186845d3'),
    'Windows': ('win', '7af887b8d1644395b5b2f536c67e58c8901e6cd5d3ae78b6d1aa94e6cb92017f'),
}
system, digest = TARGETS[platform.system()]
if platform.machine().lower() not in ('amd64', 'x86_64'):
    raise SystemExit('M1 supports x86-64 only')
prepare()
CACHE.mkdir(exist_ok=True)
name = f'pdfium-{system}-x64.tgz'
archive = CACHE / name
if not archive.exists():
    urllib.request.urlretrieve('https://github.com/bblanchon/pdfium-binaries/releases/download/chromium/8193/' + name, archive)
if hashlib.sha256(archive.read_bytes()).hexdigest() != digest:
    raise SystemExit(f'Invalid SHA-256: remove {archive} and retry')
sdk = CACHE / digest
with tarfile.open(archive) as tar:
    tar.extractall(sdk, filter='data')
OUT.mkdir(parents=True, exist_ok=True)
build = CACHE / 'native'
def run(*args):
    subprocess.run(args, check=True)
run('cmake', '-S', ROOT / 'native', '-B', build, f'-DPDFium_DIR={sdk}', '-DCMAKE_BUILD_TYPE=Release', f'-DCMAKE_INSTALL_PREFIX={OUT}')
run('cmake', '--build', build, '--config', 'Release')
run('cmake', '--install', build, '--config', 'Release')
run('cargo', 'build', '--manifest-path', ROOT/'src-tauri/Cargo.toml', '-p', 'ig-annotation-writer', '--bin', 'ig-write', '--bin', 'ig-pages', '--bin', 'ig-pixels','--bin','ig-media','--bin','ig-layer', '--release', '--locked')
if os.name=='nt':
    # Windows OCR is the operating system's own engine; only our thin wrapper is built and shipped.
    run('cargo', 'build', '--manifest-path', ROOT/'src-tauri/Cargo.toml', '-p', 'ig-ocr-win', '--release', '--locked')
writer = 'ig-write.exe' if os.name == 'nt' else 'ig-write'
shutil.copy2(ROOT/'src-tauri/target/release'/writer, OUT/writer)
pages = 'ig-pages.exe' if os.name == 'nt' else 'ig-pages'
shutil.copy2(ROOT/'src-tauri/target/release'/pages, OUT/pages)
pixels = 'ig-pixels.exe' if os.name == 'nt' else 'ig-pixels'
shutil.copy2(ROOT/'src-tauri/target/release'/pixels, OUT/pixels)
media='ig-media'+('.exe' if os.name=='nt' else '')
shutil.copy2(ROOT/'src-tauri/target/release'/media,OUT/media)
if os.name=='nt':
    from ocr_audit import windows_runtime
    shutil.copy2(ROOT/'src-tauri/target/release/ig-layer.exe', OUT/'ig-layer.exe')
    (OUT/'ocr').mkdir(exist_ok=True)
    shutil.copy2(ROOT/'src-tauri/target/release/ig-ocr-win.exe', OUT/'ocr'/'ig-ocr.exe')
    windows_runtime(OUT)
else:shutil.copy2(ROOT/'src-tauri/target/release/ig-layer', OUT/'ig-layer')
shutil.copy2(sdk / ('bin/pdfium.dll' if os.name == 'nt' else 'lib/libpdfium.so'), OUT)
shutil.copytree(sdk / 'licenses', OUT / 'licenses', dirs_exist_ok=True)
shutil.copy2(sdk / 'LICENSE', OUT / 'LICENSE.pdfium')
shutil.copy2(ROOT / 'src-tauri/annotation-writer/assets/LICENSE-Roboto.txt', OUT / 'licenses')
