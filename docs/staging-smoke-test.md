# Uji Asap Staging (penutup Phase 2)

Tujuan: membuktikan di lingkungan mirip production hal-hal yang tidak bisa dibuktikan di lokal atau di test, karena
lokal dan test berjalan sebagai superuser yang melewati Row-Level Security. Yang diuji: role `empatra_runtime`, RLS dan
kebijakan audit (termasuk kebijakan baca platform dari patch 10), hak tabel, proses web, worker, dan penjadwal, serta
alur penagihan lengkap dengan data sungguhan.

Dijalankan oleh pemilik proyek di staging. Hasilnya (keluaran SQL dan tabel hasil di bagian D) dikirim kembali ke sesi
berikutnya. Jangan menjalankan `db:seed` di staging (lihat `docs/production-notes.md` bagian 2).

## 0. Prasyarat

- [ ] Role dan database dibuat sesuai `docs/database-production.md`; `DATABASE_URL` aplikasi memakai `empatra_runtime`.
- [ ] Migrasi dijalankan dengan `empatra_owner` (`DATABASE_URL` pemilik): `./empatra-pos migrate --force`. Harapan: 16 migrasi.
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
| A3 | hanya `audit_logs` yang ber-RLS, dengan `rls=t` dan `force=t` |
| A4 | tiga kebijakan pada `audit_logs`: `insert`, `select`, `platform_select` |
| A5 | `empatra_app` hanya punya `INSERT,SELECT` pada `audit_logs` |
| A6 | `empatra_runtime` punya `SELECT,INSERT,UPDATE,DELETE` pada semua tabel aplikasi (bukti default privileges bekerja) |
| A7 | tiga indeks pengaman ada |
| A8 | 16 migrasi |
| A9 | angka jumlah baris audit platform (dipakai pembanding B3); bukan 0 bila aplikasi pernah menulis audit |
| A10 sampai A13 | kosong (data konsisten; A11 boleh berisi data lama, catat) |
| A14 | `failed_jobs = 0` |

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

## D. Hasil yang dikirim

Kirim: `hasil-owner.txt`, `hasil-runtime.txt`, dan tabel berikut (OK, GAGAL, atau TIDAK DIJALANKAN, beserta
catatan, tangkapan layar, atau log aplikasi untuk yang GAGAL).

| Butir | Hasil | Catatan |
|---|---|---|
| Prasyarat 0 | | |
| A1 sampai A14 | | |
| B1 sampai B9 | | |
| C1 sampai C11 | | |
| Versi PostgreSQL dan sistem operasi | | |

## Kriteria lulus

Semua butir A dan B sesuai harapan, C1 sampai C11 OK, dan `failed_jobs` kosong. Kegagalan pada A3 sampai A6 atau B3 sampai B8
menghentikan pembukaan Phase 3: kebijakan isolasi tenant yang dipakai semua tabel bisnis berikutnya belum terbukti.
Kegagalan yang lain dicatat dan diperbaiki dalam patch kecil sebelum atau bersamaan dengan Phase 3.
