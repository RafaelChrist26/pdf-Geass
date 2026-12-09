# M2 — Save Annotated Copy, benchmark lokal

CachyOS x86-64, Ryzen 3 2200G, MemTotal 14.210.764 KiB, kernel 6.18.60-2-cachyos-lts, Xvfb 1280×900×24, DPR 1. Test binary release, commit checkout `faedf5a2b8f204e9857783054e30b6475761480a`; SHA-256 binary serta fixture di [30 sampel mentah](m2-save-cachyos.json). Ini **bukan CI Windows atau Ubuntu**.

30 proses GUI baru, cache filesystem OS tidak dibersihkan. Fixture M1 tiga halaman 48.491 byte, 10 anotasi termasuk FreeText Latin dan persegi di halaman rotasi 90°. Dari klik Save Annotated Copy hingga status sukses (pemilih path fixture, tanpa waktu manusia): median **33 ms**, p95 nearest-rank **64 ms**, maksimum **81 ms**. Revisi +23.218 byte. 30/30: sumber identik, prefix benar, simpan kedua ke tujuan sama ditolak. Pengujian dua pembaca dijalankan terpisah dari benchmark.

PSS: jumlah proses aplikasi dan descendant dari /proc, polling 25 ms ditambah waktu enumerasi; maksimum teramati seluruh perjalanan **343,0 MiB**, maksimum dalam jendela ±50 ms sekitar simpan **341,9 MiB**. Writer singkat teramati hanya dalam 2/30 perjalanan, jadi ini bukan batas atas memori alokasi writer. M1 tidak mempunyai operasi simpan. Tidak ada klaim percepatan terhadap [baseline M1](m1-linux.md).

Reproduksi setelah `./scripts/test-m1.sh`: `GDK_BACKEND=x11 xvfb-run -a -s '-screen 0 1280x900x24' python3 scripts/benchmark-save.py /tmp/m2-save.json`. Jangan membangun ulang Tauri saat benchmark: target/release/runtime digunakan oleh GUI.
