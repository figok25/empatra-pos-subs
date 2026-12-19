# Catatan produksi

Kumpulan hal yang harus diketahui dan diatur saat aplikasi dijalankan di server, di luar kode. Diperbarui setiap kali
sebuah patch menambah kebutuhan operasional. Peran database dibahas terpisah di `docs/database-production.md`.
Status per 14 Desember 2026, setelah Phase 2 patch 10.

## 1. Tiga hal yang harus berjalan

| Proses | Perintah | Kalau mati |
|---|---|---|
| Web | `./empatra-pos` | Aplikasi tidak bisa diakses. |
| Worker antrean | `./empatra-pos queue:work` | Job tidak diproses, termasuk job expiry malam hari. |
| Penjadwal | cron setiap menit: `* * * * * cd /path/aplikasi && ./empatra-pos schedule:run >> /dev/null 2>&1` | Tidak ada job terjadwal yang dikirim. |

- Ketiganya harus dijalankan dari direktori aplikasi yang sama. Disk `local` berada di `storage/app/private` dan jalurnya
  relatif terhadap direktori kerja proses; worker dan web yang bekerja dari direktori berbeda tidak melihat berkas yang sama.
- `laravel dev` di lokal menjalankan web, worker, dan Vite, tetapi tidak menjalankan penjadwal.
- Penjadwal bekerja dalam UTC dan tidak mengejar menit yang terlewat saat server mati. Job malam
  (`ExpireOverdue`) dijadwalkan `19:00` UTC, yaitu 02:00 WIB (UTC+7, tanpa daylight saving). Kalau server mati pada jam itu,
  job tidak jalan malam itu, dan itu aman: akses tenant dihitung dari tanggal, bukan dari status yang dirapikan job, dan job
  boleh diulang kapan saja (`./empatra-pos billing:expire` mengirimnya ke antrean sekarang).
- Tugas contoh `inspire` sudah dihapus; satu-satunya jadwal adalah `billing:expire`.
- Daftar jadwal dan waktu berikutnya: `./empatra-pos schedule:list` (kolom waktu dalam UTC).

## 2. Lingkungan

- `APP_ENV=production` dan `APP_DEBUG=false`. Dalam mode production aplikasi hanya menjawab host yang sama dengan `APP_URL`,
  jadi `APP_URL` harus alamat yang dipakai pengguna. `migrate` dan `db:seed` meminta `--force`; **jangan pernah** menjalankan
  `db:seed` di lingkungan bersama (semua akun seeder memakai kata sandi factory).
- `APP_KEY` wajib ada (`./empatra-pos key:generate --show` untuk membuatnya).
- `DATABASE_URL` memakai role runtime `empatra_runtime`; migrasi dijalankan dengan role pemilik. Lihat `docs/database-production.md`.
- Antrean memakai tabel `jobs` (`QUEUE_CONNECTION=database`, antrean `default`); job yang gagal masuk `failed_jobs`.
- Artefak rilis (workflow "Linux release build") berisi biner, `public`, `resources/views`, dan folder `storage` kosong.

## 3. Bukti transfer

- Berkas disimpan di disk `local`: `storage/app/private/billing-proofs/{tenant_id}/{nama-acak}.{ekstensi}`. Hanya handler
  yang memeriksa tenant (admin tenant pemilik) atau Super Admin yang menyajikannya; folder itu tidak boleh diekspos oleh
  web server.
- **Folder `storage` harus berada di penyimpanan yang tidak ikut terhapus saat deploy** (volume atau symlink ke luar
  folder rilis) dan ikut backup bersama database. Mengganti folder rilis dengan artefak baru menghapus semua bukti
  jika `storage` tidak dipisahkan. Tabel `platform_payments` hanya menyimpan jalurnya.
- Batas 2 MB per berkas, JPEG, PNG, atau PDF (jenis dibaca dari isi). Belum ada pemindaian antivirus.
- Untuk lebih dari satu server aplikasi, ganti ke disk S3 yang privat; kode memakai `storage::response`, jadi cukup
  mengubah konfigurasi disk.

## 4. Database

- Tabel platform tanpa RLS dan tanpa hak untuk `empatra_app`: `plans`, `subscriptions`, `platform_settings`, `invoices`,
  `invoice_counters`, `platform_payments`. Role runtime membacanya dan menulisnya langsung. Tenant hanya melihat datanya
  lewat kode yang memfilter `tenant_id` secara eksplisit (`/admin/billing`); invoice milik tenant lain adalah 404.
- Entri audit dari aksi platform memakai `tenant_id` kosong karena kebijakan insert `audit_logs` menolak baris ber-tenant
  tanpa pengaturan tenant: `record` (Super Admin), `record_for_platform` (aksi tenant atas tabel platform, misalnya
  `payment.submitted`, dan `invoice.issued` atau `invoice.voided` untuk siapa pun yang menerbitkan atau membatalkan invoice), dan `record_by_system` (job, tanpa `actor_id`). Lokal dan test berjalan sebagai superuser, jadi hanya
  uji asap staging yang membuktikan ini dengan role production.
- Halaman `/platform/activity` membaca entri audit platform lewat kebijakan `audit_logs_platform_select` (`app.scope = 'platform'`, hanya dalam `AuditLog::within_platform_scope`). Hanya uji asap staging dengan role `empatra_runtime` yang membuktikannya.
- Nomor invoice `INV-TAHUN-NNNNNN` diambil dari tabel `invoice_counters` dalam transaksi pembuatan invoice. Jangan ubah
  isi tabel itu atau isi nomor manual; restore database memulihkan penghitung bersama invoicenya.
- Migrasi patch 3.6 menambah kolom `users.deactivated_at` dan indeks unik `(tenant_id, id)` pada `users` (membangun indeks
  mengunci tabel sebentar; jalankan di jam sepi, daftar uji akhir no. 22), dan membuat `user_outlets` (tabel tenant). `users`
  tetap tanpa RLS: aplikasi menulisnya di luar `within_tenant` dengan filter `tenant_id` eksplisit.

Tabel tambah-saja (`product_price_changes`, `stock_movements`): `empatra_runtime` tidak memegang `UPDATE` dan `DELETE` pada keduanya
(migrasi `secure_append_only` dan `revoke_runtime_writes`, hanya bila role `empatra_runtime` ada). Bila tabel baru dibuat dengan
SQL di luar migrasi, jalankan pencabutan yang sama. Kunci baris stok diperiksa dengan `docs/concurrency-checks.sh` (dua sesi
`psql`), dijalankan sebagai `empatra_runtime` pada staging.

## 5. Aturan bisnis yang tertanam di kode

Mengubahnya berarti mengubah kode dan deploy; belum ada pengaturan di UI.

| Aturan | Nilai | Lokasi |
|---|---|---|
| Masa tenggang setelah langganan berakhir | 7 hari | `GRACE_DAYS` di `src/models/subscription.rs` |
| Jatuh tempo invoice | 7 hari setelah terbit | `DUE_DAYS` di `src/actions/issue_invoice.rs` |
| Invoice tahunan | menagih 10 bulan untuk 12 bulan | `YEARLY_MONTHS_CHARGED` di `src/actions/issue_invoice.rs` |
| Panjang trial | 1 sampai 90 hari | validasi di `handlers/tenants.rs` |
| Berkas bukti | 2 MB, JPEG, PNG, PDF | `handlers/billing.rs` |
| Invoice belum dibayar per tenant (jalur tenant) | 1 | `actions/request_invoice.rs` |

Perilaku yang sering ditanyakan:

- Tenant ditangguhkan: semua penggunanya (admin dan kasir), termasuk sesi yang sedang berjalan, langsung melihat halaman
  "Akun ditangguhkan"; alasannya hanya ada di audit, tidak ditampilkan ke tenant.
- Langganan habis: 7 hari penuh, lalu kasir berhenti (402) sementara admin tetap bisa masuk untuk melihat tagihan dan
  membayar. Tenant tanpa langganan diperlakukan sama.
- Kasir dinonaktifkan: tidak bisa masuk, dan sesi yang sedang berjalan keluar pada request berikutnya. Sandi baru dari admin
  juga mengakhiri semua sesi kasir itu. Batas user paket menghitung admin dan kasir aktif; menonaktifkan membebaskan slot.
- Outlet dinonaktifkan: penugasan kasir tetap tersimpan dan berlaku lagi saat outlet diaktifkan.
- Pembayaran yang disetujui memulai periode baru dari saat itu; sisa waktu langganan berbayar yang belum habis ditambahkan,
  sisa trial tidak.
- Invoice yang bukti pembayarannya menunggu tidak bisa dibatalkan dan tidak di-expire; tolak atau setujui dulu.
- Tenant meminta invoice sendiri lewat tombol "Perpanjang atau pilih paket" dan boleh membatalkannya selama belum ada bukti yang menunggu; hanya satu invoice belum dibayar per tenant (Super Admin tidak dibatasi).
- Trial: mulai paling jauh 30 hari ke belakang, tambah 1 sampai 90 hari, atau akhiri sekarang (tanpa masa tenggang); hanya untuk trial yang sedang berjalan.
- Membantu tenant: buat invoice (Invoice), setujui atau tolak bukti (Pembayaran), beri trial, tangguhkan, atau aktifkan
  kembali (halaman detail tenant).

## 6. Uji asap staging sebelum production

Wajib dijalankan dengan role database production (`empatra_runtime`), karena hanya itu yang menguji RLS dan kebijakan audit.
Runbook lengkap, dengan nilai harapan dan tabel hasil, ada di `docs/staging-smoke-test.md`. SQL-nya dua skrip yang bisa
dijalankan dengan `psql -f`: `docs/staging-checks-owner.sql` (sebagai pemilik, hanya membaca) dan
`docs/staging-checks-runtime.sql` (sebagai role runtime, satu transaksi yang dibatalkan). Kedua skrip sudah dicoba pada
database lokal dengan role runtime tiruan; hasilnya cocok dengan nilai harapan. Skrip itu lalu dijalankan pemilik di staging tiruan (Windows, Laragon, role database production) pada 15 Desember 2026 dan
lulus (`docs/staging-results-2026-12-15.md`). Yang belum terbukti hanyalah menjalankannya di server Linux sungguhan
(`docs/final-test-checklist.md` butir 1).

## 7. Belum ada atau belum diputuskan

- Notifikasi (email atau WhatsApp) ke tenant untuk invoice baru, pembayaran disetujui atau ditolak, dan langganan hampir habis.
- Aturan validasi yang belum dipakai aplikasi masih berpesan Inggris; tambahkan `.message(...)` Indonesia saat memakainya.
- Daftar tenant tidak berhalaman; invoice dan pembayaran dibatasi 100 sampai 200 baris terbaru.
- Pembatasan laju unggahan, pemindaian antivirus, dan kebijakan retensi bukti.
- Runbook backup dan restore (database dan `storage`), serta rotasi `APP_KEY`.
- Faktur pajak atau e-faktur tidak dibahas.
- Uji menyeluruh akhir proyek: `docs/final-test-checklist.md`.
