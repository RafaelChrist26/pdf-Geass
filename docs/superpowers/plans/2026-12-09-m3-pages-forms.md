# M3 — operasi halaman dan AcroForm

Basis main e2ff480 (M2 lulus). M2.1 tidak menjadi dependensi; in-place nonaktif. Operasi M3 menulis PDF baru, bukan incremental dan bukan redaksi. Gunakan worker Rust terisolasi dan lopdf yang sudah berlisensi, tanpa menambah SDK/native codec.

1. Halaman: merge, split, extract, delete, reorder, rotate, crop. Uji urutan konten, CropBox/Rotate, page tree lama dengan atribut diwariskan, anotasi yang didukung, sumber byte-utuh, indeks/box invalid, input encrypted/corrupt. Tolak struktur yang referensinya belum dapat dipertahankan; jangan membuang bookmark/field diam-diam.
2. Form: buat/isi AcroForm text, checkbox, radio, dropdown; sinkronkan V/AS/AP. Flatten appearance ke konten dan buang widget/field tak terpakai. Uji nilai, render sebelum/sesudah dan teks yang dapat diekstrak. Tolak XFA/JS.
3. Broker + GUI: hanya snapshot dan picker native; simpan nama baru dengan reopen dan no-clobber; jangan kehilangan anotasi sesi yang belum dibawa ke salinan. E2E Linux/Windows, PDF.js dan Poppler pada keluaran yang sama, benchmark berlabel. Satu PR M3; jangan maju ke M4 sebelum gerbang hijau.
