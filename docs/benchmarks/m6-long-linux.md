# M6 — dokumen sintetis 1001 halaman

CachyOS x86-64, Ryzen 3 2200G, Xvfb 1280×900×24, sepuluh proses GUI release baru. `scripts/desktop.py --utility=long --save-trial`; generator `tests/m6/long_fixture.py`, 155.414 byte, tiap halaman berbagi satu stream teks. Klik Open sampai tile halaman 1 siap: median **211 ms**, p95 nearest rank **704 ms**. Gulir thumbnail lalu pilih halaman 1001 sampai tile siap: **159 / 574 ms**. Jumlah tombol thumbnail terpasang <32; puncak tersampel pohon proses **318,3 MiB PSS** (325.901 KiB). Bukan high-water eksak.

[M1](m1-linux.md): pertama pada proses baru **196 ms (n=1)**; buka hangat **83 / 115 ms (n=30)**; pindah ke scan tanpa cache **129 / 178 ms**. Mesin sama, tetapi fixture M1 tiga halaman dengan scan dan status cache berbeda; tidak menyatakan speedup/regresi. Tidak mewakili 1001 scan A4 atau dokumen kompleks.
