# Panduan uji manual 5 menit

Tujuan: memastikan alur inti terasa benar di mesin nyata, bukan hanya lulus tes otomatis. Semua memakai dokumen sintetis. Jangan memakai PDF pribadi atau kantor.

## 1. Siapkan

Linux (CachyOS atau Ubuntu), dari folder repo:

```bash
python3 tests/fixture.py /tmp/pdf-geass-demo.pdf
sha256sum /tmp/pdf-geass-demo.pdf | tee /tmp/pdf-geass-demo.sha256
npm ci && npm run tauri -- build --no-bundle
./src-tauri/target/release/pdf-geass
```

Prasyarat paket ada di [README](../README.md). Windows 10/11: Node, Rust (toolchain MSVC), dan WebView2; lalu `npm ci` dan `npm run tauri -- build --bundles nsis`. Installer tidak bertanda tangan, jadi SmartScreen akan memperingatkan; pasang hanya di PC uji. OCR Windows belum ada.

## 2. Alur (kira-kira 5 menit)

| Langkah | Yang diklik atau ditekan | Hasil yang seharusnya |
|---|---|---|
| 1 | Open (ikon folder atau Ctrl+O), pilih `/tmp/pdf-geass-demo.pdf` | Halaman tampil, thumbnail di kiri, status bar menulis `nama · 1 / N` |
| 2 | Ketik kata di kotak Find (kanan atas), Enter, F3, Shift+F3 | Hasil disorot, berpindah antar hasil dan halaman |
| 3 | Tab Comment, klik Highlight, seret di atas teks | Sorotan muncul. Tombol Highlight tampak tertekan |
| 4 | Ctrl+Z, lalu Ctrl+Y | Sorotan hilang, lalu kembali |
| 5 | Ctrl+S (atau ikon Save), beri nama baru | Footer: `Salinan tersimpan`. Tombol ini membuat salinan baru, bukan menimpa |
| 6 | Ctrl+S lagi ke nama yang sama | Pesan `sudah ada`, file sebelumnya tidak berubah |
| 7 | Ctrl+0, Ctrl+1, Ctrl+2, Ctrl+`+`, Ctrl+`-` | Fit page, 100%, fit width, perbesar, perkecil |
| 8 | Ctrl+K | Dialog Preferences. Ctrl+Shift+P membuka palet perintah |
| 9 | Tab Organize, klik Rotate | Panel kanan memilih operasi Rotate. Belum ada yang dijalankan sampai kamu menyimpan |
| 10 | Tab Protect, klik Mark redaction | Kolom mask terfokus. Tidak ada yang ditandai atau diekspor sendiri |
| 11 | Esc di setiap dialog | Dialog tertutup, fokus kembali ke tombol pemicu |
| 12 | Ubah tema dan bahasa di Preferences | Tema terang/gelap dan label ID/EN berubah, bertahan setelah aplikasi ditutup dan dibuka |

## 3. Cek file asli tetap utuh

```bash
sha256sum -c /tmp/pdf-geass-demo.sha256
```

Harus `OK`. Lalu buka salinan beranotasi di viewer lain (mis. Firefox/PDF.js atau Okular/Poppler): sorotan harus ada di halaman yang sama, dan teks harus tetap bisa dicari.

## 4. Yang perlu dicatat

- Tombol atau label yang membingungkan, teks terpotong, atau kontras sulit dibaca.
- Fokus keyboard yang tidak terlihat, atau urutan Tab yang aneh.
- Layar 1280×900: apakah area dokumen masih cukup luas?
- Apa saja yang terasa lambat (angka kasar sudah cukup).

Batas yang diketahui: Bookmarks dan Layers di panel kiri nonaktif (belum ada daftar), Print dan Email nonaktif, OCR Windows ditunda, PAdES ditunda, simpan in-place nonaktif, Windows 7 tidak didukung. Daftar lengkap: [recon.md](recon.md).
