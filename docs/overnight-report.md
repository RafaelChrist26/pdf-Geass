# Laporan M6–M8

Basis: M5 diterima (`567ed21`). Status **belum diuji** bukan lulus. Tidak ada rilis atau distribusi installer.

| Bagian | Status / bukti |
|---|---|
| M6 — review, pencarian, navigasi, komentar, aksesibilitas | Lokal CachyOS: enam tes worker, PDF.js + Poppler, GUI Ctrl+K/inspeksi/regex; [benchmark 1.001 halaman](benchmarks/m6-long-linux.md). Salinan baru untuk outline datar, label desimal, status default OCG, balasan/status komentar. Pencarian folder hanya satu tingkat, banding teks native terpisah dari raster. Shortcut utilitas hanya Ctrl+Alt+1–9. WCAG penuh belum terbukti; persistensi Windows menunggu CI. |
| M7 — edit isi, form, dekorasi | Belum terverifikasi. |
| M8 — CLI, wizard, aksesibilitas PDF, paket/offline | Belum terverifikasi. |
| Audit publikasi | Batas lisensi transitif dan inventaris paket tetap di checklist pra-rilis. Jangan unggah artefak installer pada Actions publik. |
| Eksperimen Windows OCR, 0xC000001D, in-place | M2.1: satu uji Linux dengan tiga PDF sintetis lengkap menunjukkan perubahan eksternal tetap tergeser setelah flock + recheck; in-place tetap nonaktif. Satu diagnostik Windows per isu direncanakan ketika PR dibuka; tidak mengaktifkan fitur. Impor DLL bukan bukti asal kode statis. |

Gerbang 1.0: uji lintas OS per fitur, aksesibilitas manual, pemeriksaan hukum/notice, inventaris artefak sebenarnya dan keputusan distribusi. Belum ada estimasi kalender yang terukur.
