# Kontribusi

Dokumentasikan kebutuhan sebagai perilaku dan tautkan manual publik atau spesifikasi terkait. Jangan menganalisis binary pembanding, menyalin teks UI, atau membawa aset, font, contoh PDF privat, maupun implementasi pihak lain. Gunakan fixture PDF sintetis milik proyek. Menu Inggris, bantuan Indonesia; desain dan ikon orisinal.

Kontribusi baru berlisensi Apache-2.0. Sebelum menambah dependensi, catat versi, sumber, lisensi, NOTICE, dan lisensi transitif/aset di THIRD_PARTY.md. Tiap milestone diawali asumsi yang disetujui; akhiri dengan tes, demo, matriks terbaru, keterbatasan serta risiko lisensi.

**M6–M8 / EN:** Start from a green main, demonstrate failure on an original synthetic fixture, and test the saved bytes with PDF.js and Poppler where applicable. Keep desktop and writer checks green on Ubuntu 24.04 and native Windows x64. Use the private vulnerability channel for security findings. Do not attach personal PDFs, share tokens, publish a test installer or create a release/tag. Link exact head/checks and record anything unproven in `docs/overnight-report.md`.

**Indonesia:** Cek `tests/m6`, `tests/m7` dan `tests/m8` sesuai perubahan. Tes paket dan idle menggunakan input sintetis pada runner sementara, bukan persetujuan distribusi. Untuk submit bug gunakan template dan contoh sintetis minimal.
