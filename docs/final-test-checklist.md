# Daftar uji menyeluruh akhir proyek

Dokumen hidup. Pemilik proyek memutuskan (15 Desember 2026) bahwa uji menyeluruh dilakukan di akhir proyek, sebelum production.
Setiap sesi **menambahkan** butir di sini bila ada hal yang belum terbukti dan sengaja ditunda, dengan asal dan cara mengujinya,
dan mencoret butir yang sudah dibuktikan. Jangan menghapus butir tanpa bukti.

| # | Butir | Asal | Cara menguji | Status |
|---|---|---|---|---|
| 1 | Ulang `docs/staging-smoke-test.md` di server Linux sungguhan: biner rilis, `APP_ENV=production` (pemeriksaan host `APP_URL`), tiga proses dari satu direktori, cron `schedule:run` pukul 19:00 UTC, berkas bukti bertahan setelah restart dan deploy | Staging 15 Des berjalan di Windows dan Laragon (staging-results) | Runbook yang sama, hasil dikirim ulang | Belum |
| 2 | Kunci baris dengan dua koneksi bersamaan: `lock_tenant` dan `lock_invoice` (D33, D40, D41), yaitu kirim bukti, setujui, tolak, batalkan, expire, dan penerbitan invoice serentak | Test berjalan dalam satu transaksi; hanya urutan aksi yang terbukti | Dua sesi `psql` yang saling menunggu, atau test Rust dengan dua koneksi, atau dua tab dengan klik serempak | Belum |
| 3 | Tanggal mulai trial di zona waktu selain WIB (selisih hari dihitung kalender browser) | Patch 10 (D37) | Ubah zona waktu sistem, beri trial mundur beberapa hari, cek `ends_at` | Belum |
| 4 | Halaman riwayat aktivitas dan daftar besar dengan data banyak (ribuan entri): kecepatan dan indeks | Patch 10 (D39) | Isi data uji besar di staging, ukur waktu muat | Belum |
| 5 | Aturan validasi yang belum dipakai aplikasi masih berpesan Inggris | Patch 11 (D42) | Saat aturan baru dipakai, tambahkan `.message(...)` Indonesia dan uji | Berlanjut |
| 6 | Backup dan restore database dan `storage`, rotasi `APP_KEY` | `docs/production-notes.md` bagian 7 | Latihan restore ke lingkungan kosong | Belum |
| 7 | Pembatasan laju unggahan, pemindaian antivirus, kebijakan retensi bukti | `docs/production-notes.md` bagian 7 | Keputusan dan uji | Belum |
| 8 | Bukti RLS dengan role `empatra_runtime` untuk setiap tabel bisnis baru (mulai Phase 3), termasuk pengelolaan user tanpa RLS | Phase 3 | Perluas `docs/staging-checks-*.sql` untuk tabel baru | Belum |
| 9 | Skenario penuh dari awal: tenant baru, langganan, master data, transaksi, stok, laporan, perpanjangan, penangguhan, dengan data sungguhan dan beberapa tenant sekaligus | Keputusan pemilik | Skrip skenario tertulis di Phase 6 | Belum |
| 10 | Dua permintaan serentak yang membuat outlet (klik ganda) pada tenant yang tinggal satu slot: yang kedua harus ditolak batas paket, bukan lolos | Phase 3 patch 3.1 (kunci `lock_tenant` sebelum hitung) | Dua sesi `psql` atau dua tab klik serempak, cek jumlah outlet aktif tidak melebihi batas | Belum |
| 11 | Halaman Outlet dengan role `empatra_runtime` sungguhan: daftar, tambah, ubah, aktifkan dan nonaktifkan, dan bukti bahwa tidak ada baris tenant lain yang terlihat | Phase 3 patch 3.1 (test memakai `SET LOCAL ROLE empatra_app`, bukan koneksi runtime) | Perluas `docs/staging-checks-runtime.sql`, lalu jalankan uji browser di staging | Belum |
| 12 | Pemblokiran job tenant untuk tenant yang ditangguhkan atau habis langganan (belum terbukti no. 1 di laporan Phase 2) | Keputusan 14 Phase 3: Phase 3 tidak punya job tenant | Putuskan bersama job tenant pertama (Phase 4) | Ditunda |
| 13 | Menonaktifkan gudang yang sudah punya stok: aturannya (tolak atau minta pindahkan stok) | Phase 3 patch 3.2: stok belum ada | Tentukan dan uji di Phase 4 bersama modul stok | Ditunda |
| 14 | Mengubah kode produk (SKU) yang sudah dipakai transaksi: aturan penguncian | Phase 3 patch 3.4: belum ada transaksi | Tentukan dan uji di Phase 4 bersama penjualan dan pembelian | Ditunda |
| 15 | Pencarian nama, kode, atau barcode (`contains`) pada tenant dengan puluhan ribu produk: kecepatan, dan perlu tidaknya indeks trigram | Phase 3 patch 3.4: diuji dengan puluhan baris saja | Isi 50.000 produk di staging, ukur halaman Produk dengan pencarian | Belum |
| 16 | Dua permintaan serentak yang sama-sama meminta kode otomatis (member atau supplier): harus mendapat nomor berbeda, tanpa lompatan yang membingungkan | Phase 3 patch 3.5 (kunci `lock_tenant` sebelum menaikkan penghitung) | Dua tab klik serempak atau skrip dua koneksi, cek kode tidak ada yang kembar | Belum |
| 17 | Riwayat pembelian member, total belanja, transaksi terakhir, dan pencarian member di kasir | Phase 3 patch 3.5: belum ada transaksi | Dibuat bersama penjualan di Phase 4 dan 5 | Ditunda |
| 18 | Informasi rekening supplier: desain perlindungan (enkripsi, siapa yang boleh melihat) | Phase 3 patch 3.5 menundanya | Dibuat bersama pembelian di Phase 4 | Ditunda |
