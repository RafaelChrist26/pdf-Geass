# Edit a copy / Edit salinan

**English.** Open a local PDF. Under **Properties → Content and form data**, choose the operation and **Save new copy**. Declining the picker changes nothing. Never use clipping, a watermark, a stamp, or a text box as redaction.

| Operation | Supported subset |
|---|---|
| Edit simple text block | Exact ASCII content of a single positive-case `BT Tf Td Tj ET` stream using standard WinAnsi Helvetica, Times-Roman or Courier, no custom widths/descriptor/ToUnicode. Same text origin, no reflow or fit guarantee. Unsupported blocks are rejected; **Add Text Box** explicitly selects a separate FreeText annotation. |
| Move / resize / clip / replace image | Single unfiltered page-paint stream with one axis-aligned image. Coordinates in PDF points. Replacement input is a single simple image page PDF (DeviceRGB/Gray, 8-bit). Clipping changes visibility; it does not remove image data. |
| Header/footer/centered text watermark/Bates/background/custom stamp | Select up to 100 distinct unrotated pages; Bates uses the selection order, prefix plus six digits starting at 000001. Background uses RRGGBB. A custom text stamp is a Stamp annotation with its own appearance, not an electronic signature. |
| Calculate field | Apply once to a flat text field, using an integer or `A + B`, `A - B`, `A * B`, exact `A / B` (tokens separated by spaces). Operands are integer literals or field names; optional inclusive bounds. No automatic hooks, JS interpreter, scripts or network/filesystem functions. |
| FDF/CSV | Flat scalar field data only. CSV header `field,value`, single-line UTF-8 cells. FDF accepts only the field-data subset, not actions, remote files or nested field trees. Export refuses password fields and unsafe spreadsheet cells. Imports produce a new PDF and refuse duplicate/unknown fields. Treat exported values as sensitive. |

**Indonesia.** Pilih **Properties → Content and form data**, tentukan halaman/operasi, lalu simpan ke **nama baru**. Edit teks hanya untuk blok sederhana; jika ditolak, **Add Text Box** membuat anotasi terpisah. Pangkas gambar bukan redaksi. Koordinat gambar dalam poin PDF. Kop/kaki halaman, tanda air, latar warna, Bates dan stempel teks terbatas pada halaman tanpa rotasi. Kalkulasi bilangan bulat hanya diterapkan atas perintah, tanpa menjalankan JavaScript PDF. FDF/CSV memuat nilai asli; simpan secara lokal dengan izin yang sesuai.

Bukti lokal: `tests/m7`, PDF.js/Poppler dan `scripts/desktop.py --utility=content`. Tes GUI mengedit blok lalu kedua pembaca melihat pengganti, bukan teks lama. Bukan jaminan fidelitas semua dokumen.
