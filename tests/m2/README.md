# M2 T1 — bukti writer, bukan fitur aplikasi

Linux: dari root jalankan `./scripts/test-m2-probe.sh`. Selain prasyarat M1, instal `python-gobject poppler-glib` (Arch) atau `python3-gi gir1.2-poppler-0.18` (Ubuntu). Gunakan Python sistem yang dapat mengimpor `gi`.

Probe membaca fixture dari stdin dan menulis kandidat ke stdout; tidak menerima path tujuan. Untuk masing-masing format xref (tabel/stream) tes membuat A → B → C, menambahkan satu sticky note per revisi, membandingkan **seluruh** prefix dengan input revisi itu, lalu memeriksa xref baru dan offset `/Prev`. Setelah itu PDF.js dan Poppler membuka file temp yang sama dan harus melihat tepat satu lalu dua `Text` dengan isi yang benar. Tidak ada overwrite sumber, perintah Save produksi, klaim aman untuk PDF rusak/terenkripsi, atau bukti visual untuk subtype lain pada tahap ini.
