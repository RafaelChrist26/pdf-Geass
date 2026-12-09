"""Build input only: verify before compiling FreeText; no runtime download."""
import hashlib
from pathlib import Path
from urllib.request import urlopen

FONT = Path(__file__).resolve().parents[1] / 'src-tauri/annotation-writer/assets/Roboto-Regular.ttf'
URL = 'https://raw.githubusercontent.com/googlefonts/roboto-2/38062f4b4a0be4346d07a928408da21602545e9e/src/hinted/Roboto-Regular.ttf'
SHA = '56a45233d29f11b4dfb86d248e921939d115778f87325e7ae8cc108383d6664d'

def prepare():
    if FONT.is_file():
        data = FONT.read_bytes()
    else:
        with urlopen(URL, timeout=60) as response:
            data = response.read(1024 * 1024)
    if hashlib.sha256(data).hexdigest() != SHA:
        raise ValueError('Roboto: unexpected SHA-256; do not build')
    if not FONT.exists():
        FONT.write_bytes(data)

if __name__ == '__main__':
    prepare()
