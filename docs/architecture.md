# pdf-Geass — keputusan arsitektur desktop

**Arsitektur disetujui; viewer M1 diterima, integrasi writer M2 sedang diuji.** Pilih **Tauri 2 + Rust + PDFium** dengan antarmuka React + TypeScript. PDFium menangani PDF di proses pekerja lokal; WebView hanya menampilkan hasil dan menerima interaksi. Jangan membawa dua mesin render ke installer pertama. [Matriks fitur yang disetujui](recon.md) tetap menjadi dasar prioritas.

Asumsi: desktop luring, dokumen lokal tidak tepercaya, lisensi proyek Apache-2.0. Rancangan menargetkan Windows dan Linux; urutan platform uji ditetapkan sebelum M1. Tidak ada kebutuhan mengunggah dokumen, menjalankan JavaScript dokumen, atau memasang driver printer. Desain berasal dari kebutuhan fungsional, spesifikasi PDF, dan dokumentasi publik, bukan analisis binary atau penyalinan aset.

## 1. Pilihan stack

| Pertimbangan | A — Tauri + Rust + PDFium (pilihan) | B — Electron + PDF.js (alternatif) |
|---|---|---|
| Distribusi & lisensi | Tauri MIT/Apache-2.0; PDFium inti BSD-3-Clause. WebView2/WebKitGTK mengikuti ketentuan sistem, bukan lisensi proyek. Perlu mengemas worker dan build PDFium per OS/arsitektur beserta notice transitif. | Electron MIT, PDF.js Apache-2.0. Chromium, Node, codec, CMap dan font punya notice sendiri. Chromium disertakan sehingga versi UI lebih seragam, tetapi aplikasi ikut menanggung distribusi dan pembaruan keamanannya. |
| Ukuran | Tidak perlu membawa Chromium privat bila WebView sistem tersedia. PDFium tetap binary native yang berarti; pemasangan WebView offline pada mesin bersih dapat mengurangi keunggulan ukuran. | Runtime Chromium + Node ikut paket dasar. PDF.js bisa menjadi satu-satunya renderer; menambah PDFium sebagai renderer kedua menambah ukuran serta potensi perbedaan geometri. |
| Performa & biaya implementasi | Raster dan geometri teks di worker native yang sama. Biaya terbesar yang harus dibuktikan: salin piksel ke UI, pembatalan render, memori pada zoom tinggi. Ada biaya FFI dan pengemasan native. | PDF.js worker + canvas dekat dengan UI; text layer dan prototipe viewer lebih cepat dikembangkan. Biaya raster, GC dan konsumsi memori bervariasi menurut dokumen. Tetap perlu writer yang lulus uji incremental dan jalur redaksi khusus. |
| Kegagalan utama | Variasi WebView/driver dan kualitas build PDFium per platform. Jika IPC mahal, uji tile lebih kecil sebelum mengganti stack. | Paket dasar lebih besar; renderer web harus tetap terisolasi dari Node. Konsistensi runtime menjadi alasan memilih B jika pengelolaan WebView sistem ternyata tidak layak. |

React (MIT) dan TypeScript (Apache-2.0, alat build) sama untuk kedua opsi. MuPDF tidak dipilih: distribusi AGPL membawa kewajiban berbeda dari baseline permisif; lisensi komersial bukan dependensi bebas yang bisa diasumsikan tersedia bagi fork. qpdf (Apache-2.0 pada versi modern) akan melengkapi operasi struktur, **bukan** writer incremental default.

**Cara memeriksa keputusan:** belum ada angka benchmark. Pada M1 ukur paket unduh, footprint terpasang *dengan dan tanpa* prasyarat WebView, waktu buka dingin hingga halaman pertama, latensi p95 zoom/pindah halaman, dan puncak memori seluruh proses. Gunakan mesin, DPI, build release dan fixture identik (teks panjang, scan besar, vektor padat); pisahkan cache dingin/hangat dan laporkan versi OS. Ukur paket bahasa OCR terpisah dari baseline. Jangan mengklaim A lebih cepat hanya karena native.

## 2. Batas proses dan kepemilikan data

Alur baca: **pemilih file OS → broker Rust → handle baca-saja ke worker → tile/geometri teks → UI**. Tiap tab memiliki `DocumentId`, revisi dan viewport; tidak mengubah file hanya karena pengguna memutar tampilan. Sumber adalah snapshot stabil. Hasil pekerjaan membawa ID revisi, halaman dan generasi viewport; abaikan respons usang setelah zoom, edit, atau tutup tab.

| Modul | Tanggung jawab dan batas |
|---|---|
| Core PDF | Satu worker PDFium aktif per dokumen yang sedang diproses; broker membatasi jumlah worker. Serialkan panggilan PDFium dalam satu proses. Parse, render tile dan thumbnail, baca outline/OCG, cari teks beserta quadrilateral. Indeks teks dibangun per halaman secara malas. Cache LRU berbatas byte, utamakan halaman tampak; transfer piksel biner, bukan base64. |
| Annotation engine | Model PDF-space, delta per revisi, undo/redo dalam sesi, appearance stream untuk pertukaran. Menghasilkan revisi tambahan sesuai kontrak §3; tidak pernah mengekspor redaksi. |
| Edit engine | Mengubah objek konten hanya bila target dapat dipetakan tanpa ambiguitas. Untuk merge/split/reorder/rotate gunakan worker qpdf; crop mengubah page box, bukan menghapus konten. Tulis salinan baru untuk operasi struktur, periksa referensi silang, outline dan form sebelum publikasi. |
| Forms | AcroForm dahulu; pisahkan field dari widget per halaman. Perbarui nilai `/V`, keadaan widget `/AS` bila relevan, serta appearance `/AP`. Flatten berarti menggambar appearance ke halaman lalu membuang widget dan field yang tak dipakai. Gunakan fixture untuk memilih writer M3. XFA dan skrip tak didukung: tampilkan batasan, jangan eksekusi. |
| Security | Tiga perintah berbeda: enkripsi salinan (qpdf AES-256), ekspor redaksi baru (§3), dan tanda tangan/validasi. PAdES B-B mengikat `ByteRange` ke CMS; serahkan operasi kunci privat ke penyedia OS/token. Verifikasi integritas revisi, perubahan sesudah tanda tangan, rantai sertifikat dan status pencabutan secara terpisah; offline/tidak diketahui bukan validasi penuh. |
| OCR | Worker Tesseract opsional (eng/ind). Raster halaman → kata + kotak + tingkat keyakinan → transformasi balik ke koordinat PDF → lapisan teks tak terlihat pada salinan baru. Batasi memori, sediakan batal, uji ekstraksi dan posisi; jangan OCR dari gambar praredaksi saat ekspor aman. |
| Commands & plugin | UI, shortcut, toolbar dan batch memakai registri perintah dengan schema, prasyarat, dan kemampuan baca/tulis. M1 hanya registrasi internal, tanpa pemuatan plugin pihak ketiga. Command yang menerbitkan file perlu tujuan eksplisit; batch kelak melaporkan hasil per file, tidak menimpa sumber diam-diam. |
| Settings & i18n | Simpan tema, zoom default, shortcut dan bahasa di profil lokal berversi; tanpa isi PDF, kata sandi, atau kunci. Katalog EN/ID terpisah dari logika. Default label menu/perintah Inggris, tooltip, penjelasan dan pesan pemulihan Indonesia. |

WebView tidak memperoleh shell atau path filesystem bebas. Broker hanya menerima command bertipe atas dokumen yang dipilih pengguna, memeriksa izin dan mengurus file tujuan. Worker parser/raster tidak punya jaringan atau akses tulis ke sumber; batasi CPU, waktu, piksel dan memori. Isolasi proses **bukan** sandbox otomatis: verifikasi pembatasan OS pada tiap platform sebelum rilis. Nonaktifkan aksi eksternal, JS dan XFA di baseline; crash atau timeout membatalkan job tanpa menerbitkan file parsial. Log hanya kode operasi dan galat, bukan konten, password, atau hasil pencarian.

## 3. Dua kontrak tulis yang tidak dapat saling menggantikan

| | **Save Annotations** — menambah revisi | **Export Redacted Copy** — membangun dokumen bersih |
|---|---|---|
| Invarian | Untuk input sepanjang N byte, `output[0:N] == input`. Riwayat sengaja dipertahankan. | Writer hanya boleh menerima dimensi halaman dan piksel final yang **sudah** disensor. Tidak menerima handle PDF sumber, objek sumber, atau cache tile viewer. |
| Langkah | Worker menghasilkan revisi ISO 32000 baru: anotasi/appearance, referensi halaman yang berubah, xref dan trailer yang mengacu revisi sebelumnya (`/Prev`). Spike pertama: adapter [API simpan PDFium](https://pdfium.googlesource.com/pdfium/+/refs/heads/main/public/fpdf_save.h); uji hasil aktual, bukan percaya nama flag. | Pengguna menandai area lalu menyetujui halaman pratinjau dan tujuan baru. Render **semua** halaman dengan transformasi page box/rotasi tetap; timpa piksel area pada buffer buram sebelum encoding lossless. Bulatkan batas sensor ke luar agar tidak menyisakan tepi glyph. Buat PDF image-only baru dari nol dengan objek minimum. |
| Yang tidak boleh | Tidak pakai full rewrite sebagai fallback; jangan sebut penghapusan komentar sebagai penghapusan rahasia. Tolak file yang memerlukan perbaikan struktur, enkripsi belum didukung, atau izin sertifikasi tidak jelas. Jangan klaim tanda tangan tetap sah hanya karena prefix identik. | Tidak menyalin page tree, image stream asli, alpha mask, OCR, thumbnail, layer, lampiran, JS, form, metadata Info/XMP, tanda tangan, maupun revisi lama. Tidak menempelkan kotak hitam di atas teks dan tidak memakai incremental save, bahkan pada halaman tanpa tanda. |
| Publikasi | Tulis file sementara privat di volume tujuan. Pastikan prefix cocok dan revisi terbaca; cek konflik bila sumber berubah sebelum replace atomik. Jika gagal, pertahankan sumber dan delta sesi. | Tolak tujuan yang sama/alias sumber. Validasi struktur dan daftar objek keluaran sebelum rename ke tujuan baru. Saat gagal/batal, buang sementara; jangan buat file temporer berisi raster praredaksi. File asli dan backup pengguna **tidak** dihapus. |
| Harga yang dijelaskan ke pengguna | Pembaca PDF dapat membaca revisi terdahulu. | Teks tidak lagi searchable, formulir/layer/tanda tangan tidak dipertahankan, aksesibilitas dan ketajaman vektor berkurang; ukuran dapat naik. Hanya area yang ditandai yang disensor. |

Sanitasi metadata tanpa redaksi adalah command tersendiri: full rewrite salinan, pemeriksaan Info/XMP dan metadata objek sesuai cakupan yang diumumkan. Hasil tidak berlabel “redacted”. Enkripsi juga bukan pengganti redaksi. Mengubah dokumen bertanda tangan harus memunculkan dampak terhadap tanda tangan sebelum pengguna menyimpan.

### Keputusan G2 — writer anotasi terpisah dari renderer

Gunakan **lopdf 0.48.0 (MIT)** sebagai dependensi runtime writer M2; PDFium tetap renderer. Pada G1 API PDFium tidak dapat membuat objek `Line` atau `Polygon`. Jangan menggantinya dengan stempel, ink palsu, atau full rewrite. G2 membuktikan jalur berbeda: buka snapshot dengan `IncrementalDocument`, salin dictionary halaman ke revisi baru, pertahankan referensi `Annots` sebelumnya, tambah anotasi dan Form XObject `/AP /N`, kemudian `save_to` kandidat. Jangan gunakan `save(path)` ke tujuan pengguna karena dapat membuat/truncate file.

**Bukti spike:** [writer di Ubuntu 24.04 dan Windows x64](https://github.com/RafaelChrist26/immergreen-pdf-archive/actions/runs/48287794679) lulus. Dua revisi untuk masing-masing dari 10 subtype pada fixture xref tabel dan xref stream (40 kandidat, 60 perbandingan area anotasi). Reader independen memeriksa subtype, Rect dan koordinat tambahan yang relevan (L, Vertices, QuadPoints, InkList). PDF.js + canvas dan Poppler/pdftoppm meraster **file yang sama** pada 144 dpi. Kedua gambar harus memuat tinta emerald, IoU mask ≥0,86 dan selisih RGB absolut ternormalisasi ≤0,16 pada gabungan piksel tinta, per anotasi, bukan rata-rata seluruh halaman putih. Ini kesetaraan visual bertoleransi antialiasing, bukan gambar identik per byte. Pada CachyOS lokal, IoU terendah 0,8919 dan MAE tertinggi 0,0622 (FreeText). [Workflow dua OS](../.github/workflows/m2-writer.yml); reproduksi Linux: `./scripts/test-g2.sh` (C++20, pkg-config, header inti Poppler dan pdftoppm).

**Gagal tanpa menimpa:** bandingkan prefix lengkap dan offset xref; periksa lagi byte yang dibaca dari temp, buka ulang dan gunakan `persist_noclobber`. Tes mencakup tujuan sama dengan sumber, tujuan sudah ada dan I/O gagal sesudah sebagian data ditulis. Tidak ada file tujuan parsial pada kasus yang diuji. Ini harness dengan path fixture, bukan command Tauri yang menerima path.

**Batas keputusan:** lopdf adalah parser/serializer objek, bukan mesin layout font atau pembuat appearance otomatis. Spike menyusun AP eksplisit, termasuk ExtGState Multiply untuk highlight dan font Type 3 orisinal dua glyph untuk spesimen FreeText “HI”. Ini tidak membuktikan embedding Unicode umum, pengeditan teks, semua rotasi, semua PDF terenkripsi/rusak/tersertifikasi, keutuhan tanda tangan, atau anggaran memori dokumen besar. Snapshot, kandidat, dan salinan verifikasi masih berada di memori. Seluruh matriks publikasi aman dan sandbox pekerja harus dibuktikan sebelum fitur produk. Pada akhir spike belum ada integrasi produk. Jalur aplikasi berikutnya: snapshot broker → proses `ig-write` (satu revisi untuk seluruh batch) → temp privat dan sync → validasi prefix lengkap → proses `ig-write` baru (xref, `/Prev`, ID, isi dan AP) → `persist_noclobber`. Pemilih tujuan native; WebView tidak mengirim path. Font single-line Latin memiliki CIDToGIDMap, ToUnicode, dan subset TrueType berlisensi Apache-2.0. Tes GUI menerbitkan file yang diperiksa dua reader lain; bukti spike dan E2E tetap dibedakan.

## 4. Kontrak geometri, anotasi, dan edit teks

Simpan geometri dalam **default user space halaman**, bukan CSS pixel atau koordinat tile. Simpan referensi halaman dalam sesi, `Rect`, quad atau vertex, warna, opacity, isi Unicode, author opsional, ID stabil (`/NM`), dan relasi balasan. Matriks viewport menangani CropBox ber-origin nonnol, `/Rotate`, `/UserUnit`, zoom, DPI dan pembalikan sumbu Y. Hit test memakai invers matriks yang sama. Rotasi *view* tidak menyentuh `/Rotate` halaman.

| Model pengguna | Representasi PDF (ISO 32000-2 §12.5) |
|---|---|
| Highlight / underline / strikeout | Subtype `Highlight`, `Underline`, `StrikeOut`, `/QuadPoints` per segmen teks; `/Rect` melingkupi seluruh quad. |
| Catatan, kotak teks, callout | `Text` atau `FreeText`; callout memakai `/IT /FreeTextCallout` dan `/CL`. Appearance normal `/AP /N` menjaga tampilan tanpa mengandalkan font lokal pembaca. |
| Bentuk, tinta, stempel | `Line` + `/LE` untuk panah, `Square`, `Circle`, `Polygon`, `Ink` + `/InkList`, `Stamp`; cloud memakai border effect pada bentuk yang mendukungnya. |
| Balasan dan ulasan | Objek anotasi terpisah; `/IRT` merujuk anotasi induk, `/RT` menyatakan tipe hubungan; catatan status memakai `/StateModel` dan `/State` sesuai tipe. Jangan mengandalkan kolom privat aplikasi untuk pertukaran. |

Edit teks hanya ditawarkan bila run teks, mapping karakter→glyph, encoding/font, advance dan ruang baris semuanya memadai. Untuk scan, font subset tanpa glyph pengganti, atau pemetaan ambigu: **jangan ubah objek asli**. Tampilkan pilihan **Add Text Box** / **Cancel** dengan penjelasan “Teks asli tetap ada dan dapat dicari atau disalin. Kotak teks baru bukan redaksi.” Setelah persetujuan, buat `FreeText` yang dapat dipilih, dipindah, dan di-undo. Tidak ada overlay otomatis. Uji bahwa membatalkan tidak mengubah dokumen, dan sesudah penambahan teks lama masih dapat diekstrak.

## 5. Antarmuka dan aksesibilitas

Ribbon atas mengelompokkan perintah; tab memilih dokumen aktif. Panel kiri: thumbnail, bookmark, layer. Panel kanan: properti seleksi dan utas komentar. Status bar: halaman, zoom, progres, jenis perubahan belum tersimpan. Gunakan gaya emerald datar tanpa bayangan tombol, SVG orisinal dan tema terang/gelap. Mode malam hanya mengubah tampilan, bukan warna halaman yang ditulis ke PDF. Target WCAG AA: teks biasa ≥4,5:1, kontrol/fokus ≥3:1; status redaksi tidak boleh dibedakan hanya lewat warna. Sediakan nama aksesibel, urutan fokus antarpanel, keyboard untuk buka/cari/zoom/pindah halaman, serta fokus kembali ke pemicu setelah dialog ditutup.

## 6. Register aset untuk THIRD_PARTY.md

Belum ada dependensi terpasang. Karena keluaran tahap ini satu file, tabel berikut adalah **entri siap pindah** ke [inventaris proyek](../THIRD_PARTY.md), bukan klaim bahwa artefaknya sudah diaudit. Sebelum mengunci build, catat per artefak: sumber dan versi/commit, nama file, hash, lisensi file itu sendiri, atribusi/NOTICE, cara distribusi, serta keputusan izinkan/tolak. Manifest mencakup isi binary PDFium dan paket platform, bukan hanya dependensi langsung.

| Artefak | Lisensi sendiri / sumber | Aturan distribusi |
|---|---|---|
| Font UI sistem | Syarat OS/font setempat; bukan Apache-2.0 proyek | Gunakan melalui OS. Jangan salin dari mesin pengguna atau embed ke PDF. |
| Noto Sans bila perlu font redistributable | [SIL OFL-1.1](https://github.com/google/fonts/blob/main/ofl/notosans/OFL.txt) | Audit file font persis, sertakan OFL dan atribusi; periksa syarat modifikasi/nama sebelum membuat subset untuk distribusi. |
| Codec Flate: zlib | [Zlib](https://github.com/madler/zlib/blob/develop/LICENSE) | Komponen kode, tetap entri mandiri; jaga pemberitahuan sumber. |
| Codec JPEG: libjpeg-turbo bila terdapat dalam build | [IJG dan BSD-3-Clause menurut komponen](https://github.com/libjpeg-turbo/libjpeg-turbo/blob/main/LICENSE.md) | Bawa notice sesuai versi/file aktual; jangan melabeli semua codec “BSD PDFium”. |
| Model OCR `eng.traineddata` | [tessdata_fast: Apache-2.0](https://github.com/tesseract-ocr/tessdata_fast/blob/main/LICENSE) | Paket bahasa opsional; pin snapshot dan hash file Inggris. |
| Model OCR `ind.traineddata` | [tessdata_fast: Apache-2.0](https://github.com/tesseract-ocr/tessdata_fast/blob/main/LICENSE) | Hash file Indonesia tersendiri; tidak menyimpulkan lisensi dari mesin Tesseract. |
| SDK TWAIN / DSM; SDK WIA; backend SANE | Belum ada artefak dipilih; lisensi masing-masing **belum ditetapkan**, bukan lisensi protokol | Tidak bundel SDK, driver, header atau backend sampai tiap komponen dicatat dan syarat redistribusinya diterima. Impor hasil scan tetap tersedia sebagai alternatif desain. |
| Font fallback, CMap, profil ICC, codec tambahan yang masuk binary | Berdasarkan file dalam build aktual; belum diaudit | Blokir distribusi bila file tidak teridentifikasi atau lisensi/notice tidak lengkap. Ikon/branding buatan sendiri, tanpa aset pembanding. |

## 7. Bukti penerimaan dan urutan kerja

| Gerbang | Fixture dan bukti lulus (rencana, belum dijalankan) |
|---|---|
| M1 — viewer | Golden PDF sintetis: teks Unicode, scan tanpa teks, rotated CropBox nonnol, beberapa ukuran halaman. Cocokkan halaman/thumbnail dengan raster referensi independen pada DPI tetap dan toleransi terdokumentasi; cocokkan hit serta geometri pencarian. Demo buka → cari → zoom → klik thumbnail; catat ukuran dan performa §1. |
| M2 — round-trip | Golden xref tabel/stream, input dengan revisi lama dan markup multiline. Simpan dua revisi berturut-turut; bandingkan seluruh prefix tiap kali, periksa `/Prev`, reopen di dua engine berbeda, verifikasi subtype, quad, teks dan appearance. Jika adapter gagal: batasi input secara eksplisit atau tunda M2, jangan full rewrite diam-diam. |
| M3 — struktur/form | Setelah merge/split/reorder/rotate, hitung halaman dan cek identitas visual/urutan, target bookmark serta widget. Buka kembali nilai field dan appearance di pembaca lain, bukan hanya UI sesi. |
| M4 — privasi dan keamanan | Tanam penanda berbeda di teks tampak, OCR tersembunyi, gambar, metadata, attachment dan revisi lama. Redaksi sebagian halaman yang diputar. Wajib lolos pemeriksaan objek/stream terdekode dengan allowlist, ekstraksi teks, ekstraksi gambar dan inspeksi piksel pada batas sensor; periksa bagian tak disensor tetap terbaca. Tidak cukup grep byte. Uji juga gagal/batal tanpa hasil parsial, password salah, OCR alignment serta tanda tangan rusak vs rantai tak dipercaya. |
| M5 — utilitas | Ukur pengurangan byte beserta fidelity; batch melaporkan input gagal tanpa merusak file lain. Compare dengan halaman identik dan satu halaman berbeda. Jangan klaim PDF/A sebelum satu profil lulus validator independen. |
| Lintas milestone | Round-trip fixture asli proyek; fuzz parser dan adapter geometri/save dengan corpus sintetis serta batas waktu/memori, sanitizers pada worker native, dan simpan kasus gagal minimum sebagai regresi. Uji keyboard, fokus dan kontras di kedua tema. Tiap milestone: perbarui matriks, demo singkat, laporkan tes, batas dukungan dan hasil audit lisensi. |

**Rujukan teknis:** [ISO 32000-2 dan errata publik](https://pdfa.org/resource/iso-32000-2/) — §7 struktur/revisi/enkripsi, §8–9 grafis dan teks, §12.5 anotasi, §12.7 form, §12.8 tanda tangan; [ETSI EN 319 142-1](https://www.etsi.org/deliver/etsi_en/319100_319199/31914201/) untuk profil PAdES; [model proses Tauri](https://v2.tauri.app/concept/process-model/) dan [model proses Electron](https://www.electronjs.org/docs/latest/tutorial/process-model) untuk batas runtime. Spesifikasi model data bukan bukti interoperabilitas; gerbang di atas yang menentukan dukungan.

Status eksekusi terkini ada di [matriks](recon.md). Bukti G2 berlaku untuk fixture dan writer spike; tidak mengubah status Save Annotated Copy menjadi fitur produk.
