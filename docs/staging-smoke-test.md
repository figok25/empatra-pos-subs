# Uji Asap Staging (penutup Phase 2, diperluas di patch 3.7 untuk tabel bisnis Phase 3)

Tujuan: membuktikan di lingkungan mirip production hal-hal yang tidak bisa dibuktikan di lokal atau di test, karena
lokal dan test berjalan sebagai superuser yang melewati Row-Level Security. Yang diuji: role `empatra_runtime`, RLS dan
kebijakan audit (termasuk kebijakan baca platform dari patch 10), hak tabel, proses web, worker, dan penjadwal, serta
alur penagihan lengkap dengan data sungguhan.

Bagian A sampai D memuat nilai harapan terbaru (setelah patch 3.6). Bagian E dan blok B10 sampai B21 serta A15 sampai A17 ditambahkan
untuk tabel bisnis Phase 3. Skrip SQL-nya sudah dijalankan di PostgreSQL 17 sandbox dengan tiga role sungguhan (skema dari
migrasi patch 3.6, dimuat lewat `pg_dump`), tetapi **belum di staging pemilik**; hasil sandbox bukan pengganti hasil staging.

Dijalankan oleh pemilik proyek di staging. Hasilnya (keluaran SQL dan tabel hasil di bagian D) dikirim kembali ke sesi
berikutnya. Jangan menjalankan `db:seed` di staging (lihat `docs/production-notes.md` bagian 2).

## 0. Prasyarat

- [ ] Role dan database dibuat sesuai `docs/database-production.md`; `DATABASE_URL` aplikasi memakai `empatra_runtime`.
- [ ] Migrasi dijalankan dengan `empatra_owner` (`DATABASE_URL` pemilik): `./empatra-pos migrate --force`. Harapan: 28 migrasi (setelah patch 3.6; tambah satu per migrasi baru).
- [ ] `APP_ENV=production`, `APP_DEBUG=false`, `APP_URL` sama dengan alamat yang dipakai, `APP_KEY` terisi.
- [ ] Tiga proses berjalan dari direktori aplikasi yang sama: web, `queue:work`, dan cron `schedule:run` (lihat `docs/production-notes.md` bagian 1).
- [ ] `./empatra-pos schedule:list` menampilkan satu jadwal, `billing:expire` pukul 19:00 UTC.
- [ ] Ada satu akun Super Admin. Cara membuatnya di staging tercatat oleh pemilik (seeder tidak boleh dipakai).

## A. Pemeriksaan database sebagai pemilik

```
psql "postgres://empatra_owner:...@host/empatra" -f docs/staging-checks-owner.sql > hasil-owner.txt
```

Skrip ini hanya membaca. Tiap blok mencetak judul dan nilai harapannya. Ringkasan yang harus benar:

| Blok | Harapan |
|---|---|
| A1 | `empatra_runtime`: super=f, bypassrls=f, inherit=f, login=t. `empatra_app`: login=f |
| A2 | `empatra_runtime` anggota `empatra_app` |
| A3 | 11 tabel ber-RLS, semuanya `rls=t` dan `force=t`: `audit_logs` dan sepuluh tabel bisnis (`categories`, `members`, `outlets`, `product_price_changes`, `products`, `suppliers`, `tenant_counters`, `units`, `user_outlets`, `warehouses`) |
| A4 | 13 kebijakan: tiga pada `audit_logs` (`insert`, `select`, `platform_select`) dan `tenant_isolation` (ALL) pada tiap tabel bisnis |
| A5 | `empatra_app`: `audit_logs` dan `product_price_changes` hanya `INSERT,SELECT`; sembilan tabel bisnis lain `DELETE,INSERT,SELECT,UPDATE`; tidak ada hak atas `users` atau tabel platform |
| A6 | `empatra_runtime` punya `SELECT,INSERT,UPDATE,DELETE` pada semua tabel aplikasi (bukti default privileges bekerja) |
| A7 | tiga indeks pengaman ada |
| A8 | 28 migrasi |
| A9 | angka jumlah baris audit platform (dipakai pembanding B3); bukan 0 bila aplikasi pernah menulis audit |
| A10 sampai A13 | kosong (data konsisten; A11 boleh berisi data lama, catat) |
| A14 | `failed_jobs = 0` |
| A15 | tepat empat tabel ber-kolom `tenant_id` tanpa RLS: `invoices`, `platform_payments`, `subscriptions`, `users`. Tabel lain berarti ada tabel bisnis yang lupa `tenant_table::secure` |
| A16 | 11 indeks `*_tenant_id_id_unique` (sepuluh tabel bisnis dan `users`), sasaran kunci asing gabungan |
| A17 | enam kunci asing gabungan: `outlets>warehouses`, `product_price_changes>products`, `products>categories`, `products>units`, `user_outlets>outlets`, `user_outlets>users` |

## B. Pemeriksaan RLS sebagai role runtime

```
psql "postgres://empatra_runtime:...@host/empatra" -f docs/staging-checks-runtime.sql > hasil-runtime.txt
```

Skrip ini satu transaksi yang dibatalkan di akhir; tidak ada data yang berubah. Galat yang tercetak di bawah B5 dan B7
adalah hasil yang diharapkan.

| Blok | Harapan |
|---|---|
| B1 | `empatra_runtime`, super=f, bypassrls=f |
| B2 | 0 baris terlihat tanpa scope |
| B3 | `platform_rows` sama dengan angka A9 (keduanya memakai scope platform), `tenant_rows_visible = 0` |
| B4 | `INSERT 0 1` (baris platform boleh ditambah) |
| B5 | `ERROR: new row violates row-level security policy for table "audit_logs"` |
| B6 | `UPDATE 0`, `DELETE 0`, jumlah baris sebelum dan sesudah sama |
| B7 | `ERROR: permission denied for table invoices` |
| B8 | 0 baris |
| B9 | satu baris angka tanpa galat, `failed_jobs = 0` |
| B10 | empat `INSERT 0 1` dan id dua tenant uji tercetak (data uji ikut dibatalkan di akhir) |
| B11, B12 | role tenant dengan scope tenant A mengisi satu baris di setiap tabel bisnis, lalu scope tenant B mengisi outlet dan penugasannya; tanpa galat |
| B13 | satu baris dengan semua kolom `1` dan `outlet_tenant_b = 0` (scope A tidak melihat tenant B) |
| B14 | `ERROR: new row violates row-level security policy for table "outlets"` |
| B15 | dua `ERROR ... violates foreign key constraint` (`user_outlets_tenant_id_outlet_id_foreign` dan `user_outlets_tenant_id_user_id_foreign`): penugasan lintas tenant ditolak oleh kunci gabungan |
| B16 | `ERROR: duplicate key value violates unique constraint` (pasangan user dan outlet ganda) |
| B17 | dua `ERROR: permission denied for table product_price_changes` (riwayat harga tidak bisa diubah atau dihapus oleh role tenant) |
| B18 | `ERROR: permission denied for table users` |
| B19 | semua hitungan `0` tanpa scope, lalu `ERROR: new row violates row-level security policy` (lupa `within_tenant` menghasilkan data kosong, bukan kebocoran) |
| B20 | semua hitungan `0` bagi `empatra_runtime` sendiri di luar `within_tenant`, walau tabel baru saja terisi |
| B21 | `UPDATE 1`, `UPDATE 0`, lalu tenant A `active_users = 0` dan tenant B `active_users = 1` (`users` tanpa RLS, tenant disaring oleh aplikasi) |

Catatan dari sandbox: `empatra_runtime` memegang hak penuh (termasuk `UPDATE` dan `DELETE`) pada `product_price_changes` lewat default
privileges, dan memang begitu rancangannya (A6). Sifat tambah-saja riwayat harga dijaga untuk role tenant `empatra_app` (B17); di
luar scope, role runtime tidak melihat satu baris pun (B20).

**Bila B3 menampilkan 0 padahal A9 lebih dari 0:** migrasi `add_platform_read_policy_to_audit_logs` belum berjalan atau
role runtime membaca dari tabel yang salah. Halaman Aktivitas akan kosong. Kirim hasilnya apa adanya.

## C. Alur aplikasi, dengan pemeriksaan SQL sesudah tiap langkah

Gunakan browser untuk langkah dan `psql` sebagai pemilik untuk pemeriksaannya.

**Penting untuk setiap query ke `audit_logs`:** tabel ini memakai RLS yang dipaksa, dan itu berlaku juga untuk pemilik. Tanpa scope,
`select ... from audit_logs` mengembalikan 0 baris, bukan galat, sehingga mudah disangka "tidak ada entri". Di sesi `psql` jalankan
dulu satu kali:
```sql
set app.scope = 'platform';
```
Setelah itu query audit di bawah menampilkan entri platform (yang `tenant_id`-nya kosong). Kalau Anda memakai superuser lokal
(`postgres`), RLS dilewati dan perintah itu tidak diperlukan.

**C1. Pengaturan awal.** Sebagai Super Admin: isi rekening (`/platform/settings`), buat satu paket, buat tenant dengan trial 14 hari.
Harapan di layar: tenant muncul di dashboard dengan trial berjalan.
```sql
select id, tenant_id, action, subject_type from audit_logs order by id;
```
Harapan: `platform_settings.updated`, `plan.created`, `tenant.created`, `subscription.trial_started`, semuanya `tenant_id` kosong.

**C2. Invoice.** Masuk sebagai admin tenant, buka Tagihan, klik "Perpanjang atau pilih paket", buat invoice (jalur tenant).
Lalu, sebagai Super Admin, coba membuat invoice kedua untuk tenant yang sama: harus ditolak dengan spanduk merah.
```sql
select tenant_id, details->>'requested_by_tenant' as oleh_tenant, details->>'tenant_id' as tenant_tujuan
from audit_logs where action = 'invoice.issued' order by id desc limit 3;
```
Harapan: `tenant_id` kosong, `oleh_tenant = true`, `tenant_tujuan` berisi id tenant. Ini membuktikan kebijakan insert audit untuk aksi tenant.

**C3. Bukti pembayaran.** Tenant mengunggah satu gambar kecil. Super Admin membuka berkas bukti.
```sql
select status, invoice_id from platform_payments order by id desc limit 1;
select action, tenant_id from audit_logs where action = 'payment.submitted' order by id desc limit 1;
```
Harapan: `submitted`; entri audit ada dengan `tenant_id` kosong.

**C4. Persetujuan.** Super Admin menyetujui pembayaran.
```sql
select number, status from invoices order by id desc limit 1;
select status, starts_at, ends_at from subscriptions where tenant_id = <id tenant> order by id;
```
Harapan: invoice `paid`; subscription trial menjadi `canceled`, lalu ada subscription `active` baru. Kasir tenant bisa berjualan.

**C5. Penangguhan.** Tangguhkan tenant dengan alasan, coba masuk sebagai user tenant (harus diblokir), lalu aktifkan kembali.
```sql
select action, tenant_id from audit_logs where action like 'tenant.%' order by id;
```
Harapan: `tenant.suspended` dan `tenant.reactivated`, `tenant_id` kosong.

**C6. Job malam.** Dengan worker aktif: `./empatra-pos billing:expire`.
```sql
select count(*) from jobs;          -- harapan 0 setelah beberapa detik
select count(*) from failed_jobs;   -- harapan 0
```

**C7. Restart.** Restart atau deploy ulang. Super Admin masih bisa membuka bukti dari C3. Sesi login dan antrean pulih.

**C8. Bukti tersangkut.** Jalankan A10 lagi; harapan kosong.

**C9. Riwayat aktivitas.** Sebagai Super Admin buka `/platform/activity` (halaman ini membaca audit dengan role runtime
lewat scope platform). Harapan: entri C1 sampai C5 tampil, filter tenant dan awalan aksi (`invoice.`) bekerja, nama pelaku
tampil. Sebagai admin tenant, buka `/platform/activity`: harus ditolak (403, halaman Indonesia).

**C10. Galat.** Buka alamat yang tidak ada: halaman 404 Indonesia. Lakukan aksi yang ditolak (setujui bukti yang sama dua
kali dari dua tab): kembali ke halaman dengan spanduk merah, bukan halaman galat.

**C11. Klik ganda.** Klik "Buat invoice" dua kali cepat dari akun Super Admin: hanya satu invoice terbit.

## E. Alur aplikasi Phase 3 (data master dan akun kasir)

Siapkan dua tenant dengan trial berjalan (misalnya "Toko A" dan "Toko B"), masing-masing satu admin. Beri Toko A paket dengan batas kecil
(misalnya 2 outlet, 3 user, 5 produk) dan fitur Member mati; Toko B boleh memakai paket besar.

**Penting untuk setiap query ke tabel bisnis di `psql` sebagai pemilik:** RLS dipaksa untuk pemilik juga, jadi tanpa scope hasilnya 0 baris
(bukan galat). Jalankan dulu `set app.tenant_id = '<id tenant>';` dan ganti nilainya untuk tenant lain. Tabel `users` tidak ber-RLS dan
selalu terlihat.

**E1. Outlet dan batas paket.** Sebagai admin Toko A, tambah outlet sampai batas, lalu satu lagi. Harapan di layar: spanduk merah yang
menyebut batas dan paket, bukan halaman galat. Nonaktifkan satu outlet, lalu tambah outlet baru: berhasil.
```sql
set app.tenant_id = '<id Toko A>';
select code, is_active from outlets order by id;     -- jumlah aktif tidak pernah melebihi batas
select action from audit_logs where subject_type = 'outlet' order by id;  -- outlet.deactivated, bukan entri untuk "tambah"
```

**E2. Gudang, kategori, satuan.** Tambah satu gudang, jadikan gudang default outlet, nonaktifkan gudang itu. Harapan: penonaktifan gudang yang masih menjadi
gudang default sebuah outlet ditolak dengan spanduk merah (D56); setelah outlet diberi gudang default lain, penonaktifan berhasil. Tambah satu kategori dan satu satuan.
```sql
select o.code, w.code as gudang_default from outlets o left join warehouses w on w.id = o.default_warehouse_id;
```

**E3. Produk dan riwayat harga.** Tambah produk sampai batas `max_products`, lalu satu lagi (ditolak). Ubah harga jual sekali.
```sql
select sku, sell_price, is_active from products order by id;
select count(*) from product_price_changes;          -- harapan: bertambah satu per perubahan harga
```

**E4. Supplier dan Member.** Tambah dua supplier dan (bila paket punya fitur Member) dua member. Harapan: kode otomatis berurutan tanpa
lompatan (`SUP-000001`, `SUP-000002`). Pada Toko A yang fitur Member-nya mati, buka `/admin/members`: halaman 403 Indonesia
"Fitur Member tidak tersedia di paket Anda. Perpanjang atau pilih paket yang menyertakannya.", menu Member tidak tampil.
```sql
select code, name from suppliers order by id;
select name, last_value from tenant_counters order by id;   -- satu penghitung per jenis kode, naik satu per kode
```

**E5. Akun kasir.** Sebagai admin Toko A, tambah kasir dengan satu outlet. Di jendela lain masuk sebagai kasir itu: `/kasir` menampilkan
outletnya. Lalu: (a) nonaktifkan outlet itu, muat ulang `/kasir` (outlet hilang, pesan dibedakan), aktifkan lagi; (b) nonaktifkan
kasir, muat ulang jendelanya (kembali ke Login dengan pesan), coba masuk (ditolak), aktifkan lagi; (c) ganti kata sandinya selagi ia
masuk (sesinya berakhir, sandi lama ditolak).
```sql
select id, email, role, tenant_id, deactivated_at from users where tenant_id = <id Toko A> order by id;
set app.tenant_id = '<id Toko A>';
select action, details from audit_logs where subject_type = 'user' order by id;   -- sandi tidak boleh muncul di details
select user_id, outlet_id from user_outlets;
```
Setelah itu penuhi batas `max_users` dan coba tambah kasir (ditolak dengan pesan paket), nonaktifkan satu, tambah lagi (berhasil).

**E6. Isolasi dua tenant.** Sebagai admin Toko A, buka alamat yang memuat id milik Toko B (id diambil dari `psql`):
`/admin/outlets/<id>/edit`, `/admin/products/<id>/edit`, `/admin/cashiers/<id>/edit`, `/admin/cashiers/<id>/password`. Harapan:
semuanya 404 Indonesia, dan daftar Toko A tidak memuat satu pun data Toko B. Ulangi dengan id admin Toko A sendiri pada
`/admin/cashiers/<id>/edit`: juga 404 (admin hanya mengelola kasir).

**E7. Klik ganda.** Pada paket dengan satu slot tersisa, klik "Simpan" dua kali cepat pada formulir tambah outlet, lalu pada tambah
kasir: hanya satu yang berhasil (daftar uji akhir no. 10 dan 21).

## D. Hasil yang dikirim

Kirim: `hasil-owner.txt`, `hasil-runtime.txt`, dan tabel berikut (OK, GAGAL, atau TIDAK DIJALANKAN, beserta
catatan, tangkapan layar, atau log aplikasi untuk yang GAGAL).

| Butir | Hasil | Catatan |
|---|---|---|
| Prasyarat 0 | | |
| A1 sampai A14 | | |
| B1 sampai B21 | | |
| A15 sampai A17 | | |
| C1 sampai C11 | | |
| E1 sampai E7 | | |
| Versi PostgreSQL dan sistem operasi | | |

## Kriteria lulus

Semua butir A dan B sesuai harapan, C1 sampai C11 dan E1 sampai E7 OK, dan `failed_jobs` kosong. Kegagalan pada A3 sampai A6, A15 sampai A17
atau B3 sampai B8 dan B11 sampai B20 menghentikan pembukaan Phase 4: kebijakan isolasi tenant yang dipakai semua tabel bisnis berikutnya
(stok dan transaksi) belum terbukti pada role runtime sungguhan.
Kegagalan yang lain dicatat dan diperbaiki dalam patch kecil sebelum atau bersamaan dengan Phase 3.
