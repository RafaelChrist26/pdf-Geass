# Uji OCR Windows secara privat

Tujuan: mencoba OCR bawaan Windows dari aplikasi pdf-Geass di PC Windows 10/11 x64 milikmu. Semua lokal. Jangan mengunggah installer atau artefak build ke tempat publik.

## 1. Build

Prasyarat: Git, Node 22, Python 3.12, Rust stable (toolchain MSVC), CMake, dan Visual Studio Build Tools (beban kerja C++). Dari PowerShell:

```powershell
git clone https://github.com/RafaelChrist26/pdf-Geass.git
cd pdf-Geass
git checkout feat/windows-ocr   # atau main setelah PR digabung
python scripts/runtime.py       # PDFium, worker, dan pembungkus OCR
npm ci
python scripts/notices.py
npm run tauri -- build --bundles nsis
```

Hasil:
- Installer: `src-tauri\target\release\bundle\nsis\pdf-Geass_0.1.0_x64-setup.exe` (tidak bertanda tangan, SmartScreen akan memperingatkan; pasang hanya di PC uji).
- Aplikasi tanpa installer: salin `src-tauri\runtime` ke folder `runtime` di sebelah `pdf-geass.exe` hasil `npm run tauri -- build --no-bundle`, lalu jalankan `pdf-geass.exe` dari folder itu.

## 2. Fixture (scan tanpa lapisan teks)

```powershell
python scripts/make-ocr-fixture.py eng "$env:USERPROFILE\Desktop\scan-eng.pdf"
Get-FileHash "$env:USERPROFILE\Desktop\scan-eng.pdf" -Algorithm SHA256 | Tee-Object "$env:USERPROFILE\Desktop\scan-eng.sha256"
```

Isinya satu halaman gambar bertuliskan "The green library opens today".

## 3. Alur

1. Buka `scan-eng.pdf`. Ctrl+F, ketik `green library`: **0 hasil**.
2. Panel kanan, **Privacy & OCR**: OCR language **English**, klik **Save Searchable Copy**, beri nama baru (mis. `scan-eng-ocr.pdf`). Footer menulis `Salinan OCR tersimpan: ...`.
3. Coba simpan lagi dengan nama yang sama: ditolak (`Pilih nama baru`), file tidak berubah.
4. Tutup, lalu buka `scan-eng-ocr.pdf`. Ctrl+F `green library`: **1/1**, kata tersorot pada halaman 1; tampilan halaman sama seperti sumber.
5. Buka salinan itu juga di Edge atau Firefox: Ctrl+F menemukan frasa yang sama.

## 4. Pastikan file asli utuh

```powershell
(Get-FileHash "$env:USERPROFILE\Desktop\scan-eng.pdf" -Algorithm SHA256).Hash
Get-Content "$env:USERPROFILE\Desktop\scan-eng.sha256"
```

Hash harus sama dengan yang dicatat di langkah 2.

## 5. Bahasa Indonesia (opsional)

Recognizer Indonesia adalah paket bahasa Windows. Jika belum ada, memilih **Indonesian** menampilkan pesan petunjuk pemasangan dan **tidak** memakai English. Pasang lewat Pengaturan > Waktu & bahasa > Bahasa & wilayah > tambah Bahasa Indonesia (centang fitur opsional pengenalan teks), atau di PowerShell administrator:

```powershell
Add-WindowsCapability -Online -Name Language.OCR~~~id-ID~0.0.1.0
```

Mulai ulang aplikasi, lalu:

```powershell
python scripts/make-ocr-fixture.py ind "$env:USERPROFILE\Desktop\scan-ind.pdf"
```

Ulangi langkah 3 dengan frasa `hijau menyimpan` dan bahasa **Indonesian**. Bahasa terpasang bisa dilihat dengan `src-tauri\runtime\ocr\ig-ocr.exe langs`.

## 6. Yang perlu dicatat

- Frasa tidak ditemukan setelah OCR, atau ditemukan di halaman yang salah.
- Waktu OCR terasa lama, atau halaman besar gagal.
- Pesan galat yang membingungkan.
- Hasil pada dokumen nyata sebaiknya hanya diuji dengan dokumen yang boleh kamu proses. OCR bukan redaksi: teks yang dikenali bisa salah.

Batas yang diketahui: OCR hanya untuk halaman tanpa teks asli; halaman lebih dari 10.000 piksel diperkecil oleh pembungkus; PDF terenkripsi atau bertanda tangan ditolak; Windows 7 tidak didukung.
