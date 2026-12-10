# M8: CLI dan gerbang kemasan privat

CLI adalah jalur headless executable yang sama. JSON stdin maksimum 128 KiB, perintah eksplisit, tujuan baru, hasil JSON, kode 0 sukses/2 sintaks/1 operasi. OCR dan redaksi memakai jalur worker dan validasi identik dengan GUI; tidak menerima override direktori worker dari dokumen/payload. Batch terbatas, gagal per item tidak menyembunyikan hasil lain. Simpan hanya resep lokal, bukan input/kredensial. Pemeriksaan struktur aksesibilitas bukan PDF/UA.

Tes: salinan GUI dan CLI sintetis pada dua engine; penolakan korup, tujuan ada dan opsi sensitif; tanpa display pada CLI. Paket DEB/NSIS runner-local, periksa payload dan notice, tanpa artifact/tag/release. Observasi syscall/jaringan idle, bedakan trafik WebView/runtime dan temuan terbatas dari klaim tidak pernah berkoneksi. Jangan menganggap bukti audit alat sebagai izin distribusi.
