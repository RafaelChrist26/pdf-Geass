"""Write a scan-only PDF (page image, no text layer) holding the OCR test sentence.

Usage: python scripts/make-ocr-fixture.py eng|ind OUT.pdf
Needs the runtime from `python scripts/runtime.py`. Synthetic data only.
"""
import os
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
os.environ.setdefault('IG_RUNTIME', str(ROOT / 'src-tauri' / 'runtime'))
sys.path.insert(0, str(ROOT / 'tests' / 'm4'))
from test_ocr import SENTENCES, scan  # noqa: E402

if len(sys.argv) != 3 or sys.argv[1] not in SENTENCES:
    raise SystemExit(__doc__)
out = Path(sys.argv[2])
if out.exists():
    raise SystemExit(f'Refusing to overwrite {out}')
out.write_bytes(scan(SENTENCES[sys.argv[1]]))
print(f'{out}: {SENTENCES[sys.argv[1]]!r}, image only')
