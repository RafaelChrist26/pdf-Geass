# Inventaris lisensi

## M2 — dependensi runtime writer dan perangkat tes G2

| Komponen | Peran | Lisensi / ketentuan |
|---|---|---|
| [lopdf 0.48.0](https://crates.io/crates/lopdf/0.48.0) | **Runtime**: `ig-annotation-writer` adalah dependensi normal aplikasi, bukan dev-dependency. Fitur default lopdf dinonaktifkan, versi dan checksum di `src-tauri/Cargo.lock`. Writer anotasi incremental dan worker full-rewrite ig-pages terpisah. M3 tidak membundel qpdf, pdf-lib atau mesin form tambahan. | MIT; sertakan notice upstream dan audit transitif dari graph baru. |
| Roboto Regular (Google, 2015) | Font FreeText runtime; subset per isi anotasi. Git hanya membawa notice; `scripts/prepare_font.py` mengambil font saat persiapan build, memverifikasi SHA-256 juga pada cache hit. Tidak ada unduhan oleh aplikasi. Berkas font menyatakan Apache-2.0, OS/2 fsType=0, SHA-256 `56a45233d29f11b4dfb86d248e921939d115778f87325e7ae8cc108383d6664d`. [Sumber terpin](https://github.com/googlefonts/roboto-2/blob/38062f4b4a0be4346d07a928408da21602545e9e/src/hinted/Roboto-Regular.ttf) | Apache-2.0; lisensi disertakan dalam runtime dan metadata font subset. Bukan font sistem atau font dari produk pembanding. |
| subsetter 0.2.6 dan ttf-parser 0.25.1 | Runtime; hanya font statis, fitur default nonaktif (parser memakai std). rustc-hash sudah ada pada graph. | MIT OR Apache-2.0 masing-masing |
| getrandom 0.3.4 | Entropy OS untuk kunci PDF AES-256 R6 dan password owner acak; sudah ada di lockfile, kini dependensi langsung writer. Tidak menggunakan PRNG aplikasi. | MIT OR Apache-2.0 |
| tempfile 3.27.0 | Runtime writer, temp satu volume dan publikasi no-clobber | MIT OR Apache-2.0 |
| PDF.js 5.4.624 + @napi-rs/canvas 0.1.100 | Tes CI Linux/Windows: baca anotasi dan raster AP di Node; bukan aset UI atau backend render aplikasi | Apache-2.0 dan MIT masing-masing; paket native canvas punya komponen transitif. |
| Poppler core + pdftoppm | Tes independen, inspector objek dan raster, melalui paket sistem Linux atau MSYS2 UCRT64 di Windows | GPL-2.0-or-later beserta notice komponen; tidak ditautkan ke aplikasi atau dibundel. Versi aktual dicetak pada CI. |
| Font Type 3 “HI” | Glyph vektor orisinal yang dibuat oleh generator spesimen, tidak menyalin font sistem | Apache-2.0 proyek |

Collector M1 memasukkan graph Cargo aktual ke inventory paket. Status audit lisensi transitif dan inspeksi isi installer Windows tetap menjadi gerbang **sebelum distribusi publik**.

### Probe historis G1 (PDFium), dependensi tes saja

`tests/m2/package-lock.json` mengunci PDF.js (`pdfjs-dist` 5.4.624, Apache-2.0) dan paket canvas opsional transitif untuk Node. Reader kedua: Poppler-GLib sistem (GPL-2.0-or-later, dengan komponen pihak ketiga) via PyGObject sistem (LGPL-2.1-or-later). Tidak ada reader atau dependensi npm tes M2 dalam paket aplikasi. Writer probe menggunakan SDK PDFium terpin yang sama dengan M1. Audit redistribusi tetap diperlukan sebelum rilis publik.

## Milestone 1 (Linux/Windows x86-64)

Worker C++ menautkan PDFium 160.0.8193.0 (BSD-3-Clause inti), arsip [bblanchon chromium/8193](https://github.com/bblanchon/pdfium-binaries/releases/tag/chromium%2F8193), build tanpa V8/XFA. SHA-256 Linux: `36c4e0662cd8189e43a67632dc39ed895ff80d68d51213058f17cc2d186845d3`; Windows: `7af887b8d1644395b5b2f536c67e58c8901e6cd5d3ae78b6d1aa94e6cb92017f`. `scripts/runtime.py` menyalin seluruh licenses/ dan LICENSE ke runtime terpaket; notice per komponen mengikat, bukan satu lisensi untuk seluruh binary.

| Komponen aktual | Lisensi / lokasi |
|---|---|
| Tauri 2, tauri-build, CLI, JS API | MIT atau Apache-2.0; versi Rust di Cargo.lock, JS di package-lock.json |
| rfd, serde/serde_json | rfd MIT; serde MIT/Apache-2.0 |
| React, react-dom, Vite | MIT; TypeScript Apache-2.0, @types MIT (build) |
| PDFium codecs | zlib: Zlib; libpng: libpng; libjpeg-turbo: IJG/BSD (lihat kedua notice); OpenJPEG: BSD-2-Clause |
| PDFium warna/font | Little CMS MIT, FreeType FTL/GPL (pilihan FTL), HarfBuzz notice MIT-style; ICU Unicode + third-party notices |
| Font UI | Font sistem via WebView, tanpa redistribusi. Font/data internal PDFium harus ditelusuri di sumber versi persis sebelum rilis publik. Tidak ada font tambahan atau profil ICC dari pengguna. |
| Ikon | SVG proyek asli, Apache-2.0; PNG/ICO turunannya |
| Model OCR dan SDK scanner | Tidak diunduh atau dibundel dalam M1. OCR Windows memakai mesin bawaan sistem operasi (tidak dibundel); lihat bagian "OCR Windows" di bawah |

**Audit paket aktual.** Inventaris per paket Rust (termasuk build graph) dan JS yang dikirim dibuat oleh `scripts/notices.py` di `runtime/notices/inventory.json`, dengan versi, ekspresi lisensi, sumber, dan nama berkas atribusi yang disertakan. React DOM juga menarik scheduler (MIT). Arsip SDK Windows dan Linux telah diperiksa hash-nya; keduanya memuat 18 berkas notice. Selain komponen tabel di atas ada Abseil/Highway (Apache-2.0), AGG 2.3 (lisensi permisif AGG, bukan AGG 2.5), fast_float/simdutf (notice MIT), llvm-libc (Apache-2.0 WITH LLVM-exception) dan Dragonbox (Boost-1.0 atau Apache dengan LLVM exceptions). Pembungkus distribusi SDK berlisensi MIT; inti PDFium tetap BSD. Contoh sumber font bawaan: [fontdata branch 8193](https://pdfium.googlesource.com/pdfium/+/refs/heads/chromium/8193/core/fxge/fontdata/chromefontdata/), dengan notice BSD di header file. Tidak mengambil font produk pembanding.

Bundel .deb menyertakan [gst-plugin-tauri v0.0.2](https://github.com/tauri-apps/tauri-gstreamer-plugin/tree/gst-plugin-tauri-v0.0.2) dari bundler Tauri; upstream mencantumkan Apache-2.0. SHA-256 .so aktual Linux x86-64: `7e94585bd146e20022df4fee574f10967840bae9ded3b5099a13b182cdb0d2f8`. GTK/WebKitGTK beserta sistem GStreamer adalah runtime sistem (mencakup LGPL), bukan Apache-2.0 aplikasi. WebView2 tunduk pada ketentuan Microsoft. Poppler dipakai hanya di perangkat tes (referensi M1 dan reader/raster independen M2), tidak dilink ke produk atau dibundel.

**Temuan M5 — loader Windows bukan hanya runtime OS.** Graph normal target `x86_64-pc-windows-msvc`: aplikasi → Tauri 2.13.0 → webview2-com → webview2-com-sys 0.39.1 (versi ini sudah ada di main M4). [Binding upstream terpin](https://github.com/wravery/webview2-rs/blob/edc2caf886175ccaebe86078c9cfe1ae2a187328/crates/bindings/src/lib.rs) meminta `link(name = "WebView2LoaderStatic", kind = "static")` pada MSVC; build script menyediakan lib x64. SHA-256 arsip input `x64/WebView2LoaderStatic.lib`: `89c6b872783b8f6c3cedbff618adb42082d455c615453ae10cfc753f1e8f25d8`. MIT pada metadata crate Rust **bukan** izin redistribusi binary Microsoft. Tidak adanya DLL loader di direktori NSIS juga tidak membuktikan ketiadaan linkage statik. Izin proyek: CI M5 di `RafaelChrist26/pdf-Geass` boleh membangun dan menguji paket pada runner. Ini bukan izin mengunggah artefak installer atau membuat rilis.

**Lisensi yang berlaku untuk input loader ini.** [Microsoft.Web.WebView2 1.0.3800.47 (NuGet)](https://www.nuget.org/packages/Microsoft.Web.WebView2/1.0.3800.47) · [paket asli](https://api.nuget.org/v3-flatcontainer/microsoft.web.webview2/1.0.3800.47/microsoft.web.webview2.1.0.3800.47.nupkg). SHA-256 paket `56c9f26bdd07916a2d1949fb58a5c7e434dfa1173577dca879206050c4e718db`. Anggota `build/native/x64/WebView2LoaderStatic.lib` **identik byte demi byte** dengan input crate di atas. Nuspec menunjuk `<license type="file">LICENSE.txt</license>`. [Teks Microsoft lengkap](docs/licenses/webview2-sdk-1.0.3800.47/LICENSE.txt), SHA-256 `0af8f1b807512aae39c2ac1aa4d0cae65cabecb6fd554b8439a5162a0d6eca55`; [NOTICE.txt paket, asli tanpa terjemahan](docs/licenses/webview2-sdk-1.0.3800.47/NOTICE.txt), SHA-256 `106423785c5b7eba0a8e61d1837f2132e9c828e20ad530f565d981c1df60dd90`.

> Redistribution and use in source and binary forms, with or without modification, are permitted provided that the following conditions are met:
>
> Redistributions in binary form must reproduce the above copyright notice, this list of conditions and the following disclaimer in the documentation and/or other materials provided with the distribution.

**Ya, bersyarat** untuk redistribusi bentuk biner loader SDK yang dicocokkan ini, termasuk sebagai bagian dari executable tertaut statis. Teks Microsoft juga mensyaratkan retensi pada redistribusi sumber dan melarang endorsement tanpa izin tertulis. Kesimpulan ini tidak berasal dari MIT crate dan **tidak** memperluas izin ke Evergreen Runtime, Fixed Version Runtime, bootstrapper, atau produk Microsoft lain. [Checklist wajib sebelum rilis](docs/pre-release.md).

Pemeriksaan metadata Linux yang mengikuti dependensi normal dan mengeluarkan proc-macro menemukan cssparser 0.38.0, dtoa-short 0.3.5, selectors 0.41.0 dan option-ext 0.2.0 berlisensi MPL-2.0. Graph dependensi adalah kandidat runtime, bukan daftar simbol binary; jangan hitung cssparser-macros sebagai runtime hanya karena ada di inventory. Collector Linux saat pemeriksaan juga memiliki enam entri tanpa notice root: alloc-stdlib (dua versi), dlopen2, dlopen2_derive, libappindicator-sys dan selectors. Ini bukan audit distribusi yang lulus.

**Gerbang distribusi publik:** periksa ulang font/data yang tertanam, ketentuan WebView2/NSIS dan isi installer Windows aktual. Graph Linux memuat lisensi MPL-2.0 (antara lain selectors); jangan mengubah labelnya menjadi Apache-2.0. Beberapa crate tidak mengemas berkas LICENSE di root paketnya; daftar `notices: []` perlu pemeriksaan atribusi/sumber upstream sebelum menandai distribusi legal-ready. Lockfile bukan pengganti audit NOTICE transitif. Daftar berikut adalah kandidat untuk milestone lain, bukan izin bundling.

| Kandidat | Lisensi upstream | Pemeriksaan sebelum memakai |
|---|---|---|
| [PDFium](https://pdfium.googlesource.com/pdfium/+/refs/heads/main/LICENSE) | BSD-3-Clause (inti) | Audit third_party, codec, font, notice dan opsi build binary aktual. |
| [PDF.js](https://github.com/mozilla/pdf.js/blob/master/LICENSE) | Apache-2.0 | Audit data font/CMap dan aset distribusi. |
| [pdf-lib](https://github.com/Hopding/pdf-lib/blob/master/LICENSE.md) | MIT | Pertahankan notice; periksa dependensi font. |
| [qpdf](https://github.com/qpdf/qpdf/blob/main/LICENSE.txt) | Apache-2.0 (rilis modern) | Audit provider kriptografi/build. |
| [Tesseract](https://github.com/tesseract-ocr/tesseract/blob/main/LICENSE) | Apache-2.0 | Periksa Leptonica, codec dan lisensi tiap model bahasa secara terpisah. |
| [MuPDF](https://mupdf.com/licensing) | AGPL atau komersial | Dikecualikan dari baseline permisif; tidak dibundel. |

**M4 — paket OCR sistem ditolak untuk bundel.** Tesseract itu sendiri Apache-2.0. Tetapi pada [resep UCRT64 terpin](https://github.com/msys2/MINGW-packages/tree/694a0dd79116e8ef41279f1544a14ff596e3d099/mingw-w64-tesseract-ocr), rantainya mencakup Leptonica → libtiff → [jbigkit 2.2, GPL-2.0](https://github.com/msys2/MINGW-packages/blob/694a0dd79116e8ef41279f1544a14ff596e3d099/mingw-w64-jbigkit/PKGBUILD). Memakai PNM/TSV saja tidak mengubah daftar DLL yang dibundel. [Leptonica bmf.c](https://github.com/DanBloomberg/leptonica/blob/d530b136957bedebd933bd987359d9776ee137ec/src/bmf.c) mendokumentasikan bitmap Palatino-Roman; jangan menganggap semua aset font telah lolos audit distribusi. Model eng/ind calon dari [tessdata_fast 8741641](https://github.com/tesseract-ocr/tessdata_fast/tree/87416418657359cb625c412a48b6e1d6d41c29bd): README menyebut semua data Apache-2.0; belum dipasang/dibundel sebagai fitur. Tidak ada engine/model/codec OCR yang ditambahkan ke runtime atau CI M4. Opsi: engine sistem yang pengguna pasang sendiri dan dependensi pengujian terisolir, atau bangun engine minimal yang menghindari komponen di atas dan audit binary sebelum pemakaian. Ini bukan kesimpulan bahwa GPL melarang pemakaian program terpisah.

### M6 — ekspresi reguler terbatas

Rust regex 1.13.2 (MIT OR Apache-2.0), regex-automata 0.4.19 dan regex-syntax 0.8.12 (MIT OR Apache-2.0); graph lockfile yang sudah digunakan saat M5. Notice disalin oleh collector per target. Tanpa engine JavaScript/eval, backreference atau look-around. Tidak ada data nomor/kontak eksternal untuk pencocokan pola.

### M5 — gambar dan validator arsip

`ig-media` memakai `png 0.18.1` dari lockfile (MIT OR Apache-2.0); decoder/encoder Rust, bukan paket codec OS. Closure: bitflags 2.13.2, crc32fast 1.5.6, cfg-if, fdeflate 0.3.7, flate2 1.1.11 (MIT OR Apache-2.0); miniz_oxide 0.8.9/0.9.1 dan adler2 2.0.1 (pilihan MIT); simd-adler32 0.3.10 MIT; zlib-rs 0.6.9 Zlib bila diaktifkan oleh graph. Notice Rust diinventaris per target. Tidak ada JPEG/TIFF/GPL codec baru. CalRGB menggunakan angka matriks/whitepoint, bukan profil ICC pihak ketiga.

Validator **khusus pengujian**: Apache PDFBox Preflight, PDFBox, PDFBox-IO, FontBox, XMPBox 3.0.6 dan Commons Logging 1.3.5 (Apache-2.0), enam hash JAR di `scripts/check-archive.py`. JAR test dari Maven Central memiliki LICENSE/NOTICE internal (termasuk data font Liberation/OFL); tidak ada JAR, font, profil ICC, Java runtime, atau validator dalam installer. Dokumen arsip raster tidak mengembed font. Tidak memuat plugin JPEG2000/JBIG2, Bouncy Castle, atau dependency test Maven.

### Kandidat bundel OCR minimal — bukan paket Tesseract sistem

Arsip dan payload dipin serta di-hash ulang sebelum kompilasi/staging (skrip `scripts/build-ocr.py`). Tidak mendistribusikan library sebagai SDK. Satu worker menerima RGB langsung, bukan file pengguna. Tidak menyertakan CLI upstream, training tools, viewer, PDF renderer, Palatino bitmap atau `pdf.ttf`. Normalisasi build mengosongkan dua array aset di sumber sementara; lisensi serta notice per-file tetap disalin. Hindari libstdc++/libgcc termasuk varian GPL dengan runtime exception.

| Komponen OCR | Sumber/versi | Lisensi/cakupan |
|---|---|---|
| libtesseract (static) | [5.5.1](https://github.com/tesseract-ocr/tesseract/tree/5.5.1), arsip SHA-256 `a7a3f2a7420cb6a6a94d80c24163e183cf1d2f1bed2df3bbc397c81808a57237` | Apache-2.0; hanya LSTM |
| libleptonica (static) | [1.85.0](https://github.com/DanBloomberg/leptonica/tree/1.85.0), arsip `c01376bce0379d4ea4bc2ec5d5cbddaa49e2f06f88242619ab8c059e21adf233` | BSD-2-Clause; sebagian file memiliki notice permisif sendiri (mis. encoding.c, atribusi/asli/perubahan); bawa notice |
| libtiff, jbigkit, libpng, JPEG, zlib, giflib, WebP, OpenJPEG | tidak digunakan | Seluruh switch codec OFF, tanpa fallback pkg-config; bukan komponen runtime OCR |
| libcurl, libarchive, ICU, OpenMP, libstdc++, libgcc | tidak digunakan | Tidak boleh ditautkan oleh worker |
| Linux libc, crt1 | musl yang dikirim Zig 0.14.1 | MIT dan notice komponen musl di COPYRIGHT |
| Linux libc++, libc++abi, LLVM libunwind | distribusi toolchain Zig 0.14.1, SHA-256 `24aeeec8af16c381934a6cd7d95c807a8cb2cf7df9fa40d359aa884195c4716c` | Apache-2.0 WITH LLVM-exception; lisensi per library |
| Linux compiler_rt | implementasi Zig, distribusi yang sama | MIT, dengan notice fungsi turunan musl; bukan libgcc |
| Windows MSVC STL, VC runtime dan Windows SDK import libs | toolchain native VS 2022 /MD | STL Apache-2.0 WITH LLVM-exception; komponen Microsoft mengikuti ketentuan toolchain/OS, bukan lisensi proyek. DLL platform tidak disalin. Audit map dan impor PE wajib; Windows platform runtime prasyarat yang sama dengan worker C++ M1. |
| eng.traineddata | [tessdata_fast 8741641](https://github.com/tesseract-ocr/tessdata_fast/blob/87416418657359cb625c412a48b6e1d6d41c29bd/eng.traineddata) | Apache-2.0 (README: semua data); SHA-256 `7d4322bd2a7749724879683fc3912cb542f19906c83bcc1a52132556427170b2` |
| ind.traineddata | [snapshot identik](https://github.com/tesseract-ocr/tessdata_fast/blob/87416418657359cb625c412a48b6e1d6d41c29bd/ind.traineddata) | Apache-2.0; SHA-256 `69786901da87ab8766c1ea7fbb10b28f2110c14da3f6c8f2735df131fba95d88` |

Windows: [percobaan terakhir](https://github.com/RafaelChrist26/immergreen-pdf-archive/actions/runs/48335966955/job/148416987807) menolak 34 dari 43.212 baris simbol MAP yang asal objeknya tidak terbukti. Tabel Windows di atas merupakan kandidat **ditolak untuk bundel**, bukan izin redistribusi. Tidak ada OCR, model, ig-layer atau sidecar Tesseract eksternal pada build Windows. CI memeriksa pengecualian ini pada instalasi NSIS aktual. Status kelayakan Linux ditentukan oleh audit binary CI, bukan tabel rencana ini. Platform OS/toolchain tidak boleh disalin ke direktori OCR. Pengecualian fallback eksternal hanya bila audit bundel gagal; tidak pernah mencari program di direktori dokumen atau mengunduh runtime saat membuka PDF.

Adapter scanner, signer, validator, penulis OOXML, encoder dan stack UI belum dipilih. Jangan mendistribusikan SDK driver atau font komersial berdasarkan lisensi library induk. Kunci versi, verifikasi berkas lisensi dan buat inventaris transitif sebelum integrasi.

### M8: notice offline dan batas audit paket

- Salinan LICENSE Dropbox untuk alloc-stdlib 0.2.4/0.3.0 cocok byte demi byte dengan root repo rust-alloc-no-stdlib pada `ae42d22078b98549e987d2f03d12df7b984fde47` dan `0a81fd6928ea3b33c8cd484aa4575d50ffb98012`; SHA-256 `c0c56f26d9c051cac4d200c34c84e7ae9aaa853e01a982a1df08b09931e518ae`. LICENSE MIT dlopen2 0.8.2 dan derive 0.4.3 dari [commit workspace](https://github.com/OpenByteDev/dlopen2/blob/cc80e4a0a90d499b677fdf7743699b4b3a43a989/LICENSE), SHA `39fa265207450e77c62e90c5594a06c085b655d8374c7ced4bf7894b6bd95dd2`.
- libappindicator-sys 0.10.0: kedua notice workspace [tauri-apps/libappindicator-rs](https://github.com/tauri-apps/libappindicator-rs/tree/d9cfa26a20f9f1f91869d0253acd7d5adeda9999), bukan izin umum untuk runtime GTK. selectors 0.41.0: 15/15 berkas Rust yang diperiksa memiliki header MPL. Teks MPL yang disertakan cocok dengan LICENSE cssparser 0.38.0 (`fab3dd6bdab226f1c08630b1dd917e11fcb4ec5e1e020e2c16f83a0a13863e85`); [sumber selectors persis](https://static.crates.io/crates/selectors/selectors-0.41.0.crate) SHA-256 `8322aebea94a6cc288ff884e8a49bdbceef60206c400c6c46d22e62fc4fd91a6`. Gerbang pemenuhan kewajiban source/notice MPL tetap terpisah dari inventaris.
- **Biner di luar folder runtime:** Tauri CLI 2.13.0 memasukkan `gstreamer-1.0/libgsttauriasset.so` ke DEB. Pembanding lokal SHA-256 `7e94585bd146e20022df4fee574f10967840bae9ded3b5099a13b182cdb0d2f8` cocok persis dengan digest [asset x86-64 resmi 0.0.2](https://github.com/tauri-apps/tauri-gstreamer-plugin/releases/tag/gst-plugin-tauri-v0.0.2). LICENSE-MIT, LICENSE-APACHE-2.0 dan LICENSE.spdx dari [tree tepat](https://github.com/tauri-apps/tauri-gstreamer-plugin/tree/17eb91d8402ed0286ed0be6a086acad8e10e6c15) disertakan di About luring. Dynamic NEEDED mencakup GStreamer base/core, GObject, GLib, libc/pthread/dl dan loader sistem. Grant sumber plugin bukan atribusi setiap objek Rust statis dalam biner rilis upstream; itu **tetap gerbang distribusi**.
- Generator membuat graph kandidat normal per target, inventaris termasuk build dependencies, teks notice individu serta katalog offline untuk About. Paket Windows menyertakan LICENSE/NOTICE SDK terpin; WebView2 runtime harus sudah terpasang. Audit runner membandingkan hash setiap resource dengan paket aktual. Tidak membuktikan asal setiap simbol statis, semua kewajiban redistribution, atau izin rilis. Tidak ada binary publik.

## OCR Windows: komponen sistem operasi

`runtime/ocr/ig-ocr.exe` (crate `ig-ocr-win`, Apache-2.0) hanya memanggil `Windows.Media.Ocr` milik Windows. Tidak ada Tesseract, model, `traineddata`, atau kode OCR pihak ketiga di installer; tidak ada unduhan model dan tidak ada panggilan jaringan oleh pembungkus. Dependensi Rust: crate `windows` 0.62.2 (MIT atau Apache-2.0), sudah ada di graf dependensi lewat Tauri, dan `png` 0.18.1 (sama dengan penulis PDF). Impor DLL pembungkus (13, semuanya komponen sistem atau runtime VC++): `api-ms-win-core-synch-l1-2-0`, `api-ms-win-core-winrt-l1-1-0`, `api-ms-win-crt-{heap,locale,math,runtime,stdio,string}-l1-1-0`, `combase`, `kernel32`, `ntdll`, `oleaut32`, `vcruntime140`; dikunci di `scripts/ocr_audit.py` dan diperiksa saat staging dan pada paket terpasang. Pengenal bahasa dipasang oleh pengguna melalui paket bahasa Windows.
