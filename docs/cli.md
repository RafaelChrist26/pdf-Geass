# Headless CLI / CLI tanpa antarmuka

A source build produces one executable: `immergreen-pdf` with no arguments opens the GUI. `immergreen-pdf COMMAND --json` reads **one JSON object from stdin** (maximum 128 KiB) and returns one JSON object on stdout. No passwords, telemetry, file uploads or automatic overwrites. Use **local synthetic fixtures** for evaluation. Worker isolation is not a certified OS sandbox.

```sh
immergreen-pdf --help
printf '%s\n' '{"inputs":["one.pdf","two.pdf"],"output":"combined.pdf"}' | immergreen-pdf merge --json
```

| Command | JSON in addition to `inputs` and `output` |
|---|---|
| merge | 2–16 local PDFs in order. Other ordinary commands take one PDF. |
| split | `"after":3`. Output is an **existing parent folder**. Result names the new split subfolder. |
| compress | Complete document, lossless; not-smaller fails with no new file. |
| stamp | `"pages":[1,2],"value":"Reviewed"`; supported unrotated pages, native text stamp. Page numbers begin at 1. |
| ocr | `"lang":"eng"` or `"ind"`. Linux only. Native-text pages are skipped. |
| redact | `"confirm":true,"masks":[{"page":0,"rect":[0.1,0.1,0.5,0.3]}]`. **Mask page starts at 0**. Coordinates are fractions of the visible rotated page, left/top/right/bottom. All pages become raster; no original interactive content is retained. Check masks visually first; re-open the result for review. |
| batch | Instead of top-level inputs/output, `{"jobs":[{"inputs":["one.pdf"],"output":"one.small.pdf"}]}`. 1–16 independent compression jobs. Mixed results are returned individually. |

Exit **0**: success; **1**: operation failed (including partial batch); **2**: invalid command, JSON shape or syntax. A zero exit for an operation is not an accessibility/privacy certification.

**Indonesia.** Tanpa argumen, aplikasi membuka GUI. Untuk CLI kirim satu objek JSON via stdin, bukan nama berkas JSON sebagai argumen. Semua salinan memakai tujuan baru. Split memerlukan folder induk; batch melaporkan kegagalan per berkas. Nomor halaman stamp mulai 1, sedangkan indeks halaman mask mulai **0**. Gunakan `--help` untuk ringkasan. Untuk alur GUI, **Batch wizard** menyimpan hanya jenis operasi. Memuat resep tidak memproses dokumen tanpa pemilihan berkas dan tujuan oleh pengguna.
