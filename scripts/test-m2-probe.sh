#!/usr/bin/env bash
# Linux-only feasibility gate; neither the probe nor its independent readers ship.
set -euo pipefail
cd "$(dirname "$0")/.."
python3 scripts/runtime.py
sdk="$PWD/.cache/$(sha256sum .cache/pdfium-linux-x64.tgz | cut -d' ' -f1)"
npm ci --prefix tests/m2 --ignore-scripts --no-audit --no-fund
mkdir -p .cache/m2
c++ -std=c++17 -I"$sdk/include" tests/m2/probe.cpp -L"$sdk/lib" -Wl,-rpath,"$sdk/lib" -lpdfium -o .cache/m2/probe
python="${GI_PYTHON:-python3}"
"$python" -c "import gi; gi.require_version('Poppler','0.18'); from gi.repository import Poppler; print('Poppler', Poppler.get_version())"
node -p "'PDF.js '+require('./tests/m2/node_modules/pdfjs-dist/package.json').version"
IG_M2_PROBE="$PWD/.cache/m2/probe" "$python" tests/m2/test_incremental.py -v
