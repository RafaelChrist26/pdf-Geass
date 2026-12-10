#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"
mkdir -p .cache/m2
c++ -std=c++20 tests/m4/find.cpp $(pkg-config --cflags --libs poppler) -o .cache/m2/ocr-find
python3 scripts/runtime.py
npm ci --no-audit --no-fund
python3 scripts/notices.py
node --experimental-strip-types --test tests/*.test.mjs
npm run tauri -- build --bundles deb
# Test the worker and shared library extracted from the actual Linux package.
deb=$(find src-tauri/target/release/bundle/deb -name '*.deb' -print -quit)
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
if command -v dpkg-deb >/dev/null; then dpkg-deb -x "$deb" "$tmp"; else
  entry=$(bsdtar -tf "$deb" | grep '^data\.tar')
  bsdtar -xOf "$deb" "$entry" | bsdtar -xf - -C "$tmp"
fi
worker=$(find "$tmp" -name ig-worker -type f -print -quit)
test -x "$worker"
python3 scripts/ocr_audit.py "$(dirname "$worker")/ocr" .cache/ocr/audited.json
export IG_RUNTIME="$(dirname "$worker")"
python3 scripts/package-audit.py src-tauri/runtime "$IG_RUNTIME" "$tmp"
if [[ ${GITHUB_ACTIONS:-} == true && ${RUNNER_ENVIRONMENT:-} == github-hosted ]]; then
  python3 scripts/audit-installed-deb.py "$deb" "$tmp"
else
  IG_DESKTOP_BINARY="$tmp/usr/bin/immergreen-pdf" python3 -m unittest discover -s tests/m8 -v
fi
python3 -m unittest discover -s tests -v
python3 tests/fixture.py '.cache/m1 fixture.pdf'
cargo test --manifest-path src-tauri/Cargo.toml --release --locked
# The GUI smoke must not enable a path-taking webview command in the product.
cargo build --manifest-path src-tauri/Cargo.toml --release --locked --features 'tauri/custom-protocol,desktop-test'
GDK_BACKEND=x11 xvfb-run -a -s '-screen 0 1280x900x24' python3 scripts/desktop.py
GDK_BACKEND=x11 xvfb-run -a -s '-screen 0 1280x900x24' python3 scripts/desktop.py --pages
GDK_BACKEND=x11 xvfb-run -a -s '-screen 0 1280x900x24' python3 scripts/desktop.py --forms
for op in offline idle; do GDK_BACKEND=x11 xvfb-run -a python3 scripts/desktop.py --utility="$op"; done
for op in --split --merge --redact --compress --ocr-eng --ocr-ind; do GDK_BACKEND=x11 xvfb-run -a -s '-screen 0 1280x900x24' python3 scripts/desktop.py "$op"; done
