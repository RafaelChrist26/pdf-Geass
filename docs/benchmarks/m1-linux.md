# M1 — hasil lokal CachyOS, bukan CI

**Mesin:** CachyOS x86-64, kernel 6.18.60-2-cachyos-lts; AMD Ryzen 3 2200G (4 CPU logis), RAM tersedia bagi OS 13,55 GiB, grafis Raven Ridge/Vega. Build release pada commit `f323c3d`, rustc 1.100.0, PDFium 160.0.8193.0, WebKitGTK 2.54.2, Mesa 26.2.6. X11 virtual Xvfb 1280×900, viewport halaman 948×656 CSS px, DPR 1. Mesa melaporkan DRI3 tidak tersedia; **ini bukan benchmark desktop dengan akselerasi GPU yang terverifikasi**.

**Fixture:** PDF sintetis 48.491 byte, tiga halaman: teks, teks berotasi dengan CropBox nonnol, scan grayscale 2048×3072 pada halaman 1200×1800 pt. SHA-256 `56fc4b981833a0846a8bc774b036b4cf5e91a038c1d1b882f4858de81dca90c7`. Gambar berpola sengaja mudah dikompres: latensi ini tidak mewakili semua scan atau PDF vektor kompleks.

| Durasi end-to-end di WebView aktual | n | Median | p95 |
|---|---:|---:|---:|
| Buka pertama dalam proses baru | 1 | 196 ms | — |
| Buka ulang, proses aplikasi hangat, sesi PDF baru | 30 | 83 ms | 115 ms |
| Pindah ke halaman scan pada 100%, tile viewport belum di-cache | 30 | 129 ms | 178 ms |
| Kembali ke halaman scan 100%, cache hangat | 30 | 34 ms | 47 ms |
| Zoom halaman besar dari 100% ke 150% | 30 | 126 ms | 162 ms |
| Geser viewport halaman besar ke y=1100 CSS px pada 150% | 30 | 138,5 ms | 163 ms |

Jam monotonic WebView (`performance.now`), dari aktivasi kontrol sampai seluruh tile viewport yang diharapkan sudah digambar dan callback frame berikutnya tiba. Buka memakai pemilih fixture di batas dialog: mengukur interaksi aplikasi, **bukan waktu manusia memilih file, peluncuran aplikasi, atau cold disk**. Cache OS tidak di-flush. p95 adalah nearest rank. Satu run pengukuran akhir selesai, 30/30 iterasi berhasil. Saat pengembangan, run pendahuluan pernah gagal karena harness membaca canvas sebelum tile zoom siap; ukur ulang setelah memperbaiki sinkronisasi, tanpa memasukkan run gagal dalam persentil.

**Memori:** PSS gabungan pohon proses aplikasi (broker, WebView/network, worker bila aktif) 277,5 MiB idle sebelum Open dan **368,0 MiB puncak teramati** selama alur. Pengukur Linux menunggu 100 ms antarsampel ditambah biaya membaca `/proc` (median interval aktual 121 ms). Ada 185 sampel, satu tidak lengkap saat pergantian proses; sampel tidak lengkap tidak dipakai untuk angka puncak. Tidak ada PID yang diamati masih ada 250 ms sesudah aplikasi keluar. Bukan jaminan batas atas alokasi dan tidak menghitung server Xvfb sebagai memori aplikasi.

**Paket lokal:** .deb release 8.734.526 byte (8,33 MiB); payload terurai sekitar 27,55 MiB (`du -sb` pada data staging, termasuk direktori/notice). Angka ini **tidak termasuk** WebKitGTK, GTK, library sistem atau toolchain. .deb ini hasil build Arch, bukan sertifikasi kompatibilitas Ubuntu.

## Reproduksi dan bukti

- [Data per percobaan, sampel proses dan identitas binary](cachyos-x86_64.json). Jangan gabungkan berkas maupun persentil antar-mesin. Belum ada angka Ubuntu CI/Windows.
- Setelah prasyarat README dan `./scripts/test-m1.sh` sukses, binary release berfitur `desktop-test` siap. Dari root repo: `GDK_BACKEND=x11 xvfb-run -a -s '-screen 0 1280x900x24' python3 scripts/desktop.py --bench .cache/hasil-mesin-ini.json`. Jika binary biasa sudah menggantikannya, ulangi skrip tes dahulu. Simpan keluaran lokal dan CI dengan nama berbeda; harness juga mencatat origin, hostname, OS, kernel, CPU, commit dan hash binary.
- Suite CachyOS: **4 tes UI/logika**, **9 tes runtime/golden** dari worker paket .deb, **1 tes Rust broker**, **1 perjalanan UI desktop**; exit 0. Xvfb/xauth lokal tersedia di PATH dari paket CachyOS yang diekstrak tanpa instalasi sistem. Pengujian desktop mengotomasi pemilihan fixture, bukan dialog portal OS. Input diverifikasi tidak berubah.
- Workflow Ubuntu 24.04 dan Windows 2022 x64 tersedia sejak commit bootstrap. Belum ada remote atau run GitHub Actions di sesi ini; status lintas platform **belum terverifikasi**. Tidak ada angka CI yang disubstitusi dari hasil lokal.
