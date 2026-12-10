# pdf-Geass

**Pra-rilis — tidak ada installer resmi.** Repo `pdf-Geass` berisi kode sumber pdf-Geass, viewer/editor PDF desktop lokal. [Verifikasi M5 dan batas fitur](docs/recon.md#m5--verifikasi-snapshot-publik) mencatat hasil CI Ubuntu dan Windows di repo ini. Tautan historis M1–M4 merujuk ke arsip privat.

OCR tersedia hanya di Linux x86-64. **OCR Windows, tanda tangan PAdES, dan simpan in-place (M2.1) belum tersedia.** Gunakan **Save Annotated Copy** untuk menyimpan ke nama baru. Distribusi installer tetap diblokir sampai audit lisensi transitif dan isi paket terpasang selesai, serta ada persetujuan eksplisit.

Proyek independen ini tidak berafiliasi dengan atau didukung oleh Tracker Software maupun PDF-XChange. Kode proyek berlisensi Apache-2.0; komponen pihak ketiga mengikuti lisensi masing-masing. Stack: React/TypeScript, Tauri 2/Rust dan PDFium dalam proses worker terpisah. Worker C++ kecil memakai header publik SDK langsung agar tidak menduplikasi deklarasi FFI; broker dan dialog tetap dikelola Rust.

**English:** Source-only pre-release, no official installer. Windows OCR, PAdES signatures and in-place saves remain disabled. Save to a new filename. [Review and verification limits](docs/recon.md) · [content editing (EN/ID)](docs/m7-editing.md) · [CLI examples (EN/ID)](docs/cli.md) · [overnight status](docs/overnight-report.md). Do not attach private documents to bug reports.

**Indonesia:** Ctrl+K membuka palet utilitas. **About** menampilkan notice terpasang secara offline; daftar notice bukan izin distribusi. NSIS pengujian lokal memerlukan WebView2 Evergreen yang sudah terpasang dan tidak mengambil bootstrapper. Tidak ada updater aplikasi atau telemetri yang dikonfigurasi. Perilaku jaringan runtime sistem berbeda dari kode aplikasi.

## Prasyarat Linux x86-64

Perlu Node.js **22.13+** (atau LTS yang lebih baru) dengan npm, Rust/Cargo **stable** yang mendukung Cargo.lock, Python ≥3.12, CMake, compiler C++, WebKitGTK 4.1, Xvfb dan xauth. Periksa `node -v; cargo -V; python3 --version`. Untuk Cargo langsung pada checkout baru, jalankan `python3 scripts/prepare_font.py` lebih dahulu (Roboto terpin dan diverifikasi; font tidak dilacak Git). `scripts/runtime.py` dan `scripts/test-g2.sh` sudah menjalankan langkah ini. Mesin build pertama perlu internet untuk registry, SDK PDFium terverifikasi SHA-256 serta alat bundling; viewer terpasang bekerja lokal.

**Ubuntu 24.04 (acuan GitHub Actions):**

```sh
sudo apt update
sudo apt install -y build-essential cmake ninja-build binutils pkg-config libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev libssl-dev libxdo-dev python3 xvfb xauth dpkg dbus-x11
```

Pasang Node LTS dan Rust stable melalui distribusi resmi atau pengelola versi Anda; jangan mengandalkan versi Node bawaan Ubuntu 24.04. CI memakai setup-node dan rustup.

**CachyOS / Arch (mesin dev):**

```sh
sudo pacman -S --needed base-devel cmake ninja binutils pkgconf webkit2gtk-4.1 gtk3 libayatana-appindicator librsvg openssl xdotool python libarchive xorg-server-xvfb xorg-xauth nodejs npm rust
```

Jika Rust dikelola `rustup`, pertahankan toolchain stable yang ada alih-alih memasang paket `rust` yang konflik. Desktop biasa membutuhkan backend file picker/portal desktop yang berfungsi. Untuk sesi CI headless tersedia file picker fixture **hanya** pada build khusus tes.

## Tes — satu baris (Ubuntu maupun Arch)

```sh
python3 scripts/build-ocr.py && npm ci --prefix tests/m2 --ignore-scripts && ./scripts/test-m1.sh
```

Jalankan dari checkout sebagai pengguna biasa. Skrip mengambil SDK terpin, membangun native worker, memasang node_modules dari lockfile, mengumpulkan notice, menjalankan tes UI, membangun .deb release dan mengetes worker **hasil ekstraksi .deb** (tanpa memasangnya), mengetes pergantian sesi broker, lalu mencoba alur interaktif di WebKitGTK aktual dalam Xvfb. Golden geometri/warna memakai raster referensi Poppler 26.10.0; referensi disimpan dalam repo. Untuk tes OCR, instal juga Poppler (di bawah). CI Windows membangun NSIS native dan smoke-test worker dari instalasi sementara. Konfigurasi CI bukan bukti job telah lulus.

## Demo singkat

Sesudah tes, buat fixture sendiri dengan `python3 tests/fixture.py /tmp/immergreen-demo.pdf`. Untuk menjalankan build biasa pada mesin dev:

```sh
npm run tauri -- build --no-bundle && ./src-tauri/target/release/pdf-geass
```

Pilih **Open** (Ctrl+O), cari **leaf** (Ctrl+F): tiga hit pada dua halaman, termasuk halaman kedua yang diputar. Enter/Shift+Enter berpindah hasil. Coba **Fit width**, **Fit page**, **+ / −** atau Ctrl++/Ctrl+−. Klik thumbnail ketiga untuk scan tanpa text layer. Thumbnail dapat dinavigasi dengan fokus dan tombol panah. M1 tidak memiliki jalur simpan.

### M2 — Save Annotated Copy (branch integrasi)

Buka fixture, pilih alat di **Tool**. Markup teks dimulai dan berakhir pada karakter asli, bukan area kosong. Untuk **Text box**, isi **Properties → Text**, lalu tarik kotaknya. Coba `Halo, ini teks é ñ`; font Latin disubset dari Roboto yang disertakan, bukan font sistem. Untuk **Polygon**, klik setiap titik dan tekan Enter. Alternatif keyboard: fokus permukaan halaman, panah untuk pindah, Spasi untuk memilih titik, Enter untuk menyelesaikan. Gunakan **Undo**/**Redo**, lalu **Save Annotated Copy** dan pilih **nama yang belum ada**. Buka salinan untuk melihat revisi tersimpan. Revisi lama tetap dapat dibaca; ini **bukan redaksi**.

Tambahan prasyarat khusus tes dua reader: Ubuntu `sudo apt install libpoppler-private-dev poppler-utils`; Arch/CachyOS `sudo pacman -S --needed poppler`. PDF.js dan canvas terpin lewat lockfile di `tests/m2/`. Tes writer, lalu GUI aktual termasuk pemeriksaan file keluarannya:

```sh
./scripts/test-g2.sh && IG_INTEROP=1 ./scripts/test-m1.sh
```

FreeText mendukung satu baris Latin dengan glyph yang tersedia, bukan shaping umum. Writer menolak glyph di luar cakupan, dokumen rusak/terenkripsi/bertanda tangan, dan tujuan yang sudah ada. Tidak ada simpan in-place di jalur ini. Lihat [rencana integrasi](docs/superpowers/plans/2026-12-09-m2-integration.md) untuk gerbang CI.

### M3 — Pages dan Forms

Pada panel Properties, pilih operasi dan nomor halaman (mulai 1). **Reorder** memerlukan seluruh nomor tepat sekali, **Extract** menerima urutan pilihan, **Delete** tidak boleh mengosongkan dokumen. **Merge** menambahkan file yang dipilih sesudah PDF aktif. **Split** menyimpan dua bagian di subfolder baru. Rotasi dalam kelipatan 90°, CropBox dalam poin default PDF (bukan sensor). Simpan ke nama baru; buka kembali hasil untuk operasi berikutnya. Jika ada anotasi sesi, buka dahulu salinan beranotasinya.

**Forms**: buat text/checkbox/radio/dropdown di halaman aktif, isi field lewat nama, atau flatten semua widget. Untuk radio/dropdown, pisahkan pilihan dengan koma. Checkbox memakai Yes/Off. Tidak mencakup XFA, field bertingkat kompleks, rich text, button aksi, atau JavaScript. Untuk merge/pemisahan/perubahan urutan, dokumen dengan outline, tujuan bernama, tag, layer, tautan aktif atau form ditolak daripada menghapus referensinya. Flatten menulis AP ke konten halaman dan **bukan** cara menghapus informasi rahasia. Lihat [benchmark lokal](docs/benchmarks/m3-linux.md).

### M4 — jalur uji OCR (draft)

OCR berjalan di dua platform dengan mesin berbeda, keduanya lokal (tanpa cloud, tanpa unduhan model diam-diam). **Linux x86-64:** Tesseract statis (Ninja/binutils). **Windows x64:** mesin bawaan Windows (`Windows.Media.Ocr`) lewat pembungkus kecil `runtime/ocr/ig-ocr.exe`; tidak ada Tesseract, model, atau paket OCR pihak ketiga di installer. Bahasa yang tersedia di Windows mengikuti paket bahasa OS (English biasanya ada; Indonesia perlu dipasang, lihat [panduan uji privat](docs/windows-ocr-private-test.md)); bahasa yang belum terpasang menghasilkan pesan jelas, tidak pernah diam-diam memakai English. Di Linux, jalankan `python scripts/build-ocr.py` sebelum bundling; Zig, source dan model untuk build pertama dikunci SHA-256. Tidak perlu paket Tesseract sistem. Jangan paketkan runtime lama jika audit build sekarang gagal. [Closure dan model](THIRD_PARTY.md).

Pilih **OCR language → English / Indonesian → Save Searchable Copy** dan nama baru. Halaman scan dirender lokal pada 144 dpi. Halaman yang sudah memiliki karakter asli dilewati, termasuk halaman campuran. Lapisan tak terlihat dapat salah mengenali kata. OCR **bukan redaksi**. PDF terenkripsi/bertanda tangan ditolak. PAdES ditunda; simpan in-place tetap nonaktif.

**Batas M1:** satu dokumen, ≤128 MiB, ≤10.000 halaman, skala raster ≤32.768 px per sisi, cache piksel UI 32 MiB. Tidak membuka dokumen yang mensyaratkan password. Cari literal tanpa OCR (maksimum 256 unit UTF-16 per kueri). Worker adalah isolasi proses, **bukan sandbox OS yang telah diaudit**. Gunakan fixture/dokumen tepercaya untuk evaluasi ini; jangan menyatakan aman memproses sembarang PDF sebelum hardening. Paket runtime sistem dan aset punya lisensi sendiri.

[Rekon fitur](docs/recon.md) · [Arsitektur](docs/architecture.md) · [Rencana & tes](docs/superpowers/plans/2026-12-09-m1-viewer.md) · [Benchmark lokal](docs/benchmarks/m1-linux.md) · [Lisensi dependensi](THIRD_PARTY.md) · [Kontribusi](CONTRIBUTING.md) · [Pelaporan keamanan](SECURITY.md) · [Inventaris sumber dan aset](docs/source-publication.md)
