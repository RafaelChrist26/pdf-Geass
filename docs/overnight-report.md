# Laporan M6–M8

Basis: M5 diterima (`567ed21`). Status **belum diuji** bukan lulus. Tidak ada rilis atau distribusi installer.

| Bagian | Status / bukti |
|---|---|
| M6 — review, pencarian, navigasi, komentar, aksesibilitas | Lokal CachyOS: enam tes worker, PDF.js + Poppler, GUI Ctrl+K/inspeksi/regex; [benchmark 1.001 halaman](benchmarks/m6-long-linux.md). Salinan baru untuk outline datar, label desimal, status default OCG, balasan/status komentar. Pencarian folder hanya satu tingkat, banding teks native terpisah dari raster. Shortcut utilitas hanya Ctrl+Alt+1–9. WCAG penuh belum terbukti. [Persistensi Windows dua proses lulus](https://github.com/RafaelChrist26/pdf-Geass/actions/runs/48439016083/job/148785398951), kontras Preferences 9,98 / 9,13. Cakupan AA yang masih terbuka: pembaca layar native, urutan baca PDF, reflow 400%, semua keadaan kontrol, masukan alternatif dan pemeriksaan manual. |
| M7 — edit isi, form, dekorasi | Lokal CachyOS: 8 tes worker, PDF.js/Poppler dan satu proses GUI menyimpan edit teks sebenarnya. Penggantian hanya pada stream teks standar sederhana; crop gambar bukan redaksi; formula bilangan bulat diterapkan eksplisit, bukan JS. [Batas dan panduan](m7-editing.md). CachyOS x86-64, Ryzen 3 2200G, 10 proses worker baru (debug, fixture 48.491 → 48.410 byte), ganti blok teks: median 6,50 ms, p95 nearest-rank 10,27 ms, tidak termasuk GUI/validasi eksternal. Belum diterima lintas OS. |
| M8 — CLI, wizard, aksesibilitas PDF, paket/offline | Belum terverifikasi. |
| Audit publikasi | Batas lisensi transitif dan inventaris paket tetap di checklist pra-rilis. Jangan unggah artefak installer pada Actions publik. |
| Eksperimen Windows OCR, 0xC000001D, in-place | M2.1: satu uji Linux dengan tiga PDF sintetis lengkap menunjukkan perubahan eksternal tetap tergeser setelah flock + recheck; in-place tetap nonaktif. [Satu run Windows](https://github.com/RafaelChrist26/pdf-Geass/actions/runs/48439016225/job/148785397411): dumpbin /dependents dari worker SHA-256 `65d75b22778fec563557b37f87dca94d2f93489dd708c115a1e99d688f87744f` melaporkan impor Windows/CRT; tidak membuktikan asal kode statis, tidak dipaketkan. Wide reader dibangun dan dijalankan sekali dengan GDB; ada warning “control reaches end of non-void function” pada wmain, tetapi keluaran tersaring tidak menunjukkan instruksi salah atau stack yang memastikan penyebab. Kedua investigasi ditutup tanpa retry. |

[PR M6 #2](https://github.com/RafaelChrist26/pdf-Geass/pull/2): percobaan CI pertama: writer Ubuntu gagal pada unduhan validator PDFBox (Maven HTTP 429), bukan hasil validasi PDF. Fallback mirror dengan SHA-256 yang sama; Preflight tetap wajib.

Gerbang 1.0: uji lintas OS per fitur, aksesibilitas manual, pemeriksaan hukum/notice, inventaris artefak sebenarnya dan keputusan distribusi. Belum ada estimasi kalender yang terukur.
