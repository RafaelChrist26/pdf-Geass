# Laporan M6–M8

Basis: M5 diterima (`567ed21`). Status **belum diuji** bukan lulus. Tidak ada rilis atau distribusi installer. Data uji sintetis. Estimasi 1.0 belum dapat dipertanggungjawabkan dalam tanggal: minimum satu siklus audit hak/notice dan hardening, uji manual aksesibilitas, lalu kandidat lintas OS baru dan persetujuan eksplisit.

| Bagian | Status / bukti |
|---|---|
| M6 — review, pencarian, navigasi, komentar, aksesibilitas | Lokal CachyOS: enam tes worker, PDF.js + Poppler, GUI Ctrl+K/inspeksi/regex; [benchmark 1.001 halaman](benchmarks/m6-long-linux.md). Salinan baru untuk outline datar, label desimal, status default OCG, balasan/status komentar. Pencarian folder hanya satu tingkat, banding teks native terpisah dari raster. Shortcut utilitas hanya Ctrl+Alt+1–9. WCAG penuh belum terbukti. [Persistensi Windows dua proses lulus](https://github.com/RafaelChrist26/pdf-Geass/actions/runs/48439016083/job/148785398951), kontras Preferences 9,98 / 9,13. Cakupan AA yang masih terbuka: pembaca layar native, urutan baca PDF, reflow 400%, semua keadaan kontrol, masukan alternatif dan pemeriksaan manual. |
| M7 — edit isi, form, dekorasi | Lokal CachyOS: 8 tes worker, PDF.js/Poppler dan satu proses GUI menyimpan edit teks sebenarnya. Penggantian hanya pada stream teks standar sederhana; crop gambar bukan redaksi; formula bilangan bulat diterapkan eksplisit, bukan JS. [Batas dan panduan](m7-editing.md). CachyOS x86-64, Ryzen 3 2200G, 10 proses worker baru (debug, fixture 48.491 → 48.410 byte), ganti blok teks: median 6,50 ms, p95 nearest-rank 10,27 ms, tidak termasuk GUI/validasi eksternal. [PR M7 #3](https://github.com/RafaelChrist26/pdf-Geass/pull/3) digabung `60fa2c2` setelah head `a8ffa87` hijau pada [desktop dua OS](https://github.com/RafaelChrist26/pdf-Geass/actions/runs/48444865500) dan [writer dua OS](https://github.com/RafaelChrist26/pdf-Geass/actions/runs/48444865668). |
| M8 — CLI, wizard, aksesibilitas PDF, paket/offline | Lokal CachyOS: CLI merge/split/compress, redaksi dengan konfirmasi, OCR Inggris dan batch campuran diuji; About luring/cek struktur/resep diuji melalui GUI. Trace idle Linux 10.001 ms, 83 task, 0 tujuan IP non-loopback (connect/send dengan alamat); bukan pengamatan Windows atau semua perilaku runtime. CLI kompresi sintetis 6.292.840 → 26.042 byte, 10 proses baru pada Ryzen 3 2200G, median 325,81 ms, p95 nearest-rank 911,73 ms, termasuk startup, proses worker dan publikasi; bukan performa korpus nyata. Stamp CLI dan semua tes M8 saat pengukuran lulus dari DEB ekstraksi lokal, belum disamakan dengan instalasi native runner. Hasil final tiap OS dan hash head: lihat Checks dan catatan penutupan [PR M8 #4](https://github.com/RafaelChrist26/pdf-Geass/pull/4). |
| Audit publikasi | Contoh DEB integrasi CachyOS: **675 file**, 672 resource, 658 dokumen notice; tree manifest SHA-256 `1a3e42c78c9d17c279455c5fac2e218ae606af77278a4c63e005bd522a3defa1`. Graph lokal 319 kandidat normal, 0 tanpa sumber terpin/notice root sesudah suplementasi; bukan bukti hak tiap simbol. Plugin GStreamer luar-runtime cocok dengan digest upstream, closure statis belum terbukti. [Audit dan risiko](../THIRD_PARTY.md) · [gerbang](pre-release.md). Tidak mengunggah installer.  |
| Eksperimen Windows OCR, 0xC000001D, in-place | M2.1: satu uji Linux dengan tiga PDF sintetis lengkap menunjukkan perubahan eksternal tetap tergeser setelah flock + recheck; in-place tetap nonaktif. [Satu run Windows](https://github.com/RafaelChrist26/pdf-Geass/actions/runs/48439016225/job/148785397411): dumpbin /dependents dari worker SHA-256 `65d75b22778fec563557b37f87dca94d2f93489dd708c115a1e99d688f87744f` melaporkan impor Windows/CRT; tidak membuktikan asal kode statis, tidak dipaketkan. Wide reader dibangun dan dijalankan sekali dengan GDB; ada warning “control reaches end of non-void function” pada wmain, tetapi keluaran tersaring tidak menunjukkan instruksi salah atau stack yang memastikan penyebab. Kedua investigasi ditutup tanpa retry. |

[PR M6 #2](https://github.com/RafaelChrist26/pdf-Geass/pull/2) digabung `8c5e786` sesudah head `fece6f0` hijau: [kedua desktop](https://github.com/RafaelChrist26/pdf-Geass/actions/runs/48441111524), [kedua writer](https://github.com/RafaelChrist26/pdf-Geass/actions/runs/48441111350). Cakupan WCAG tetap parsial. Percobaan CI pertama: writer Ubuntu gagal pada unduhan validator PDFBox (Maven HTTP 429), bukan hasil validasi PDF. Fallback mirror dengan SHA-256 yang sama; Preflight tetap wajib.

**M8 Ubuntu, percobaan 1:** semua 675 berkas terpasang lewat dpkg cocok dengan payload, CLI terpasang lulus; [desktop](https://github.com/RafaelChrist26/pdf-Geass/actions/runs/48447875058/job/148816182915) lalu timeout pada smoke GUI. Reproduksi pada layout yang sama (Xvfb 1280×900): fokus SVG saat pointer-down menggeser halaman **−138 px** sebelum pointer-up; seleksi Highlight gagal menemukan karakter. Perbaikan mempertahankan fokus keyboard tapi memakai `preventScroll` pada fokus oleh pointer. Tes melarang perpindahan permukaan antara kedua event; tidak memperpanjang timeout atau melonggarkan pemeriksaan PDF.

**M8 Windows, percobaan 1:** [job 148816182557](https://github.com/RafaelChrist26/pdf-Geass/actions/runs/48447875058/job/148816182557) gagal gerbang idle yang asli: 51 sampel dalam 10.002 ms, maksimum **1 peer TCP non-loopback** pada pohon aplikasi. Tidak ada PDF terbuka. Bukti ini tidak mengungkap pemilik tepat, payload, telemetri, atau identitas tujuan. NSIS temporer sebelumnya terpasang dengan Evergreen 131.0.2903.86 yang sudah ada; 548 file (546 resource), 536 notice. About luring, wizard sanitasi dan CLI terpasang lulus sebelum gerbang idle gagal. Percobaan berikutnya meminta runtime WebView2 menonaktifkan kegiatan jaringan latar opsional; tidak menggunakan firewall, proxy lokal, host override, atau mengabaikan sertifikat. Tetap menghitung semua peer non-loopback; laporkan peran/kelas port tanpa IP atau baris perintah privat. Status setting bukan bukti keberhasilan.

### Hasil native M8: head implementasi `e8eb125`

[Desktop Ubuntu 24.04 + Windows x64](https://github.com/RafaelChrist26/pdf-Geass/actions/runs/48450283821) dan [writer kedua OS](https://github.com/RafaelChrist26/pdf-Geass/actions/runs/48450283907) hijau. CLI terpasang, About luring, resep sanitasi dengan pilihan eksplisit, dan cek struktur lulus. Kedua GUI juga menyimpan penggantian teks, penempatan gambar, nilai hasil kalkulasi, dan stamp; PDF.js dan Poppler memeriksa hasil sesuai masing-masing skenario.

| Runner | Bukti paket temporer | Bukti idle tanpa PDF terbuka |
|---|---|---|
| Ubuntu | dpkg: 675 file, 672 resource, 658 notice; SHA-256 manifest pohon `6447f662324feefa7a6ba569483033abed08cb3d75d3eec36060a2e6dafa69db` | 10.002 ms; 84 task; tracer mengamati 0 tujuan IP loopback dan 0 non-loopback pada syscall yang diperiksa. Kontrol lokal datagram terdeteksi. |
| Windows | NSIS: 554 entri; 548 file terpasang, 546 resource, 536 notice; SHA-256 pohon `5d2b7863c4248cbea28519bbe19b0c4bce5d101817d04a0efa51674edbce95ff`. Evergreen 131.0.2903.86 sudah ada. | 42 sampel tabel TCP dalam 10.012 ms; maksimum 0 peer non-loopback. Tidak menangkap UDP, koneksi antarsampel, atau aktivitas sistem di luar pohon. |

Hasil awal Windows (1 peer) tetap tercatat; hasil kedua tidak membuktikan flag tunggal sebagai penyebab atau meniadakan semua lalu lintas. Graph dependensi normal: 319 kandidat Linux, 242 Windows, 0 arsip tak ditemukan; bukan audit semua simbol tertaut. Installer tidak dipublikasikan. Nomor build dan digest ini hanya untuk kandidat yang diukur, bukan kandidat distribusi.

Diagnostik aksesibilitas native CachyOS/AT-SPI gagal mengumpulkan bukti setelah **3 percobaan**; dihentikan, tidak diulang. [Rincian dan batas WCAG/PDF-UA](accessibility-scope.md).

Gerbang 1.0: uji lintas OS per fitur, aksesibilitas manual, pemeriksaan hukum/notice, inventaris artefak sebenarnya dan keputusan distribusi. Belum ada estimasi kalender yang terukur.


## Pembaruan: shell UI dan ganti nama (PR #5–#8)

Semua digabung ke `main` hanya setelah empat job CI hijau pada SHA head yang dikunci saat merge. Rincian dan tautan run per PR: [docs/recon.md](recon.md#shell-ui-klasik-pr-58--bukti-native-dua-os).

| Kategori | Isi |
|---|---|
| Sudah merge, lulus native dua OS | Shell UI (#5), tombol anotasi dan operasi halaman (#6), ganti nama ke pdf-Geass (#7), tombol Form dan Protect (#8). Head: `123cb02`, `f811298`, `827dc0a`, `14c83d1` |
| Lulus lokal saja | Screenshot headless dengan backend tiruan; `tsc`, build, 15 tes unit |
| Belum terbukti | Kualitas tampilan dan alur di mesin nyata, aksesibilitas penuh, Windows 7, daftar Bookmarks dan Layers, OCR Windows, PAdES, simpan in-place (M2.1) |

Catatan proses: run pertama #5 gagal di Windows karena bug nyata (`ui/Preferences.tsx` bentrok dengan `ui/preferences.ts` pada sistem berkas yang tidak membedakan huruf besar/kecil); diperbaiki dan dijaga oleh `tests/case-collision.test.mjs`. Perbedaan perilaku dari manual: palet perintah dipindah ke Ctrl+Shift+P, Ctrl+0 kini Fit Page dan Ctrl+1 ukuran asli.

Panduan uji manual: [manual-test.md](manual-test.md). Tidak ada installer, tag, atau release yang dipublikasikan.
