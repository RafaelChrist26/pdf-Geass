# M5 — hasil lokal

CachyOS x86-64, Ryzen 3 2200G, kernel 6.18.60-2-cachyos-lts. Satu percobaan worker per dokumen. Rasio = **byte salinan yang diterbitkan / byte sumber**, bukan persentase penghematan. Waktu mencakup pemanggilan worker sampai hasil/kegagalan, **tidak** termasuk GUI atau pemeriksaan pembaca. Lima dokumen bukan sampel representatif; tidak ada klaim median/p95 atau estimasi untuk PDF lain.

| Jenis / dokumen | Input (byte) | Output (byte) | Rasio | ms |
|---|---:|---:|---:|---:|
| Scan — Turing 1936 | 2.198.146 | 2.156.514 | 98,11% | 28,7 |
| Brosur bergambar — IRS 4224 | 378.987 | 357.423 | 94,31% | 15,0 |
| Publikasi teks — IRS Publication 1 | 324.302 | 198.153 | 61,10% | 5,7 |
| Office — kalender Microsoft Word 2016 | 80.003 | ditolak: tidak lebih kecil | — | 6,0 |
| Office — manual LibreOffice Writer | 72.142 | 71.634 | 99,30% | 3,2 |

[Manifest sumber + hash](../../tests/m5/corpus.json), [pengukuran mentah](m5-corpus.json), [prosedur](../../scripts/benchmark-m5-compress.py). Tiap salinan yang diterbitkan dibandingkan dengan sumber: teks, geometri, field, anotasi dan raster PDF.js (skala 0,5); font, teks layout dan raster Poppler (sisi terpanjang 400 piksel). Hash sumber dicek kembali. Kontrol terpisah mengandung field terisi, dua anotasi dan font tertanam. Kedua reader dibandingkan dengan **hasil masing-masing** sebelum kompresi, bukan satu sama lain. Skala pengujian terbatas; tidak membuktikan semua PDF identik pada semua resolusi.

Batch GUI, Xvfb 1280×900, satu percobaan kontrol campuran: satu PDF valid, satu rusak, satu tujuan sudah ada. **117 ms**, PSS pohon proses tertinggi yang tersampel **324,5 MiB** (332.243 KiB); satu salinan, dua penolakan, isi tujuan lama dan semua input tetap. Ini pengukuran perjalanan GUI dari tombol sampai laporan per file, bukan throughput korpus nyata atau puncak alokasi eksak.
