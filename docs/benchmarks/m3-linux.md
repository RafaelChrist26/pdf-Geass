# M3 — desktop, lokal CachyOS x86-64

CachyOS x86-64, AMD Ryzen 3 2200G, Xvfb 1280×900×24 DPR 1, build release dengan picker tes. Klik sampai status UI setelah verifikasi PDFium, flush dan publikasi. Sepuluh sesi GUI segar per operasi, cache OS hangat/tidak dibersihkan; fixture 48.491 byte (merge: dua input). Pembaca eksternal dijalankan terpisah. PSS adalah maksimum pohon proses yang **teramati** (sampling 25 ms ditambah enumerasi), bukan batas puncak alokasi. p95 nearest-rank pada n=10 sama dengan maksimum. [Data mentah, kernel, SHA build](m3-cachyos.json).

| Operasi | median ms | p95 ms | peak PSS MiB |
|---|---:|---:|---:|
| Reorder 3,1,2 |52,5|92|348,3|
| Buat satu text field |37,5|120|346,8|
| Merge dua PDF |32,5|48|334,4|
| Split menjadi dua PDF |46,5|68|341,1|

Reproduksi Linux: setelah tes desktop jalankan `GDK_BACKEND=x11 xvfb-run -a -s '-screen 0 1280x900x24' python3 scripts/benchmark-m3.py /tmp/m3.json`. Bukan benchmark Windows atau runner CI.
