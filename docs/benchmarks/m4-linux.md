# M4 — ekspor dari GUI, mesin terpisah

**Ubuntu CI final**, 24.04.5 LTS x86_64, AMD EPYC 7763, kernel 7.0.0-1020-azure: 10 sesi per operasi. Inggris median/p95 **154/180 ms per halaman**, peak PSS teramati **368,2 MiB**; Indonesia **150/189 ms per halaman**, **364,5 MiB**. Redaksi tiga halaman **393/407 ms per dokumen**, **492,7 MiB**. [Log CI dan hash build](https://github.com/RafaelChrist26/immergreen-pdf/actions/runs/48337518807/job/148422536294). Tidak ada angka OCR Windows: fitur ditunda.

CachyOS x86_64, kernel `6.18.60-2-cachyos-lts`, AMD Ryzen 3 2200G, Xvfb 1280×900×24. Sepuluh sesi aplikasi segar per operasi, bergantian, cache OS tidak dikosongkan. Waktu dari klik sampai GUI mengonfirmasi publikasi, termasuk render, worker/model baru, penulisan, flush dan pemeriksaan buka ulang. Reader independen berjalan sesudah pengukuran. PSS adalah maksimum teramati seluruh pohon proses mulai buka hingga keluar (interval 25 ms ditambah enumerasi), bukan alokasi OCR saja.

| Fixture | Median | p95 nearest-rank | PSS maksimum |
|---|---:|---:|---:|
| OCR `eng`, 1 halaman scan 510×160 pt, 144 dpi | 131 ms/halaman | 151 ms/halaman | 324,2 MiB |
| OCR `ind`, ukuran yang sama | 129,5 ms/halaman | 185 ms/halaman | 341,7 MiB |
| Redaksi, 3 halaman, satu mask | 352,5 ms/dokumen | 407 ms/dokumen | 421,5 MiB |

[30 observasi dan hash aplikasi](m4-cachyos.json). SHA-256 worker OCR `dcb553c17216632a35919c0b3abe42449d0297329d40866557a428ef09fdbeb9`. Dua fixture OCR sintetis kecil dan bersih, bukan estimasi A4, dokumen miring atau akurasi bahasa umum. Pada salinan GUI PDF.js `PDFFindController` dan Poppler `TextOutputDev::findText` menemukan **seluruh frasa**; RGB render tetap identik. Word box memakai batas horizontal kata dan tinggi baris yang sama agar pencarian frasa tidak pecah. Font bitmap diagnostik dan jalur PNG di Leptonica tidak disertakan; pesan diagnostiknya bukan fallback komponen sistem.
