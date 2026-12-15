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
