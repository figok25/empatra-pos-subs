# Isolasi Tenant

Keputusan Phase 1: isolasi tenant memakai dua lapis. Lapis pertama adalah filter `tenant_id` di aplikasi.
Lapis kedua adalah PostgreSQL Row-Level Security (RLS), supaya satu query yang lupa filter tetap tidak
membocorkan data tenant lain. Blueprint 6.1 mengikuti dokumen ini.

## Cara kerja

1. `resolve_tenant` (`src/http/middleware/tenant_resolve.rs`) menaruh tenant milik user yang login ke context
   sebagai `tenant_id`. Job yang di-dispatch dari request mewarisi nilai itu.
2. `within_tenant(async || { ... })` (`src/models/tenant.rs`) menjalankan kerja bisnis dalam satu transaksi
   sebagai role `empatra_app` dengan `app.tenant_id` terisi. Tanpa tenant aktif, fungsi ini gagal dan kerjanya
   tidak dijalankan. Job yang menyentuh tabel bisnis juga wajib memakainya.
3. Policy RLS pada tabel bisnis hanya meloloskan baris yang `tenant_id`-nya sama dengan `app.tenant_id`.

Seluruh request sengaja tidak dibungkus satu transaksi: session, cache, dan queue ikut transaksi aktif dan
akan berjalan sebagai role terbatas.

## Tabel baru yang terikat tenant

Setiap migrasi tabel bisnis wajib memuat kolom `tenant_id` (FK ke `tenants`, `NOT NULL`, ber-indeks) dan
pernyataan berikut, dengan `nama_tabel` diganti:

```sql
ALTER TABLE nama_tabel ENABLE ROW LEVEL SECURITY;
ALTER TABLE nama_tabel FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON nama_tabel
    USING (tenant_id = NULLIF(current_setting('app.tenant_id', true), '')::bigint)
    WITH CHECK (tenant_id = NULLIF(current_setting('app.tenant_id', true), '')::bigint);
GRANT SELECT, INSERT, UPDATE, DELETE ON nama_tabel TO empatra_app;
GRANT USAGE, SELECT ON SEQUENCE nama_tabel_id_seq TO empatra_app;
```

`NULLIF` wajib: koneksi yang dipakai ulang melaporkan nilai kosong, bukan `NULL`. Setiap tabel bisnis juga
butuh test akses silang tenant di `tests/` (blueprint 10.1).

Sejak Phase 3 patch 3.1, pernyataan itu tidak ditulis tangan lagi: akhir migrasi tabel bisnis memanggil
`crate::tenant_table::secure(tx, "nama_tabel").await` (`src/tenant_table.rs`). Helper itu juga membuat indeks unik
`(tenant_id, id)`, target FK gabungan untuk tabel anak. Aturan tambahan:

- **FK tidak tunduk pada RLS.** Postgres memeriksa foreign key tanpa RLS, jadi baris tenant A bisa menunjuk baris tenant B
  lewat id. Tabel anak memakai FK gabungan `(tenant_id, x_id) -> induk (tenant_id, id)`.
- **Parameter rute bukan model.** Pengikatan model rute berjalan di luar `within_tenant`; role runtime produksi tidak
  melihat satu baris pun di sana (404 untuk semua, padahal test sebagai superuser lulus). Handler tabel tenant memakai
  `Params<u64>` dan mencari rekaman di dalam `within_tenant`.
- **Aturan `unique` dan `exists` pada `#[validate]` berjalan di luar scope** dan di produksi selalu lolos. Cek keunikan
  dilakukan di aksi, di dalam `within_tenant`, dengan indeks unik database sebagai pengaman terakhir.
- **Batas paket dan kunci tenant di luar scope.** `empatra_app` tidak punya hak atas `tenants`, jadi `lock_tenant` dan
  pembacaan langganan dilakukan di luar `within_tenant`, lalu hitung dan simpan di dalamnya, semuanya dalam satu
  `db::transaction` (`src/actions/outlets.rs` adalah contohnya).

## Tabel tanpa RLS

`users`, `tenants`, `plans`, `subscriptions`, `platform_settings`, `invoices`, `invoice_counters`, `platform_payments`, `sessions`, `cache`, `jobs`, dan tabel platform lain tidak diberi RLS. Login mencari user
sebelum tenant diketahui, dan session, cache, serta queue berjalan di luar scope tenant.

`users` ditulis dan dibaca di luar `within_tenant`, dengan filter `tenant_id` eksplisit di setiap query (`actions/cashiers.rs`). Tabel anak yang menunjuk `users` (`user_outlets`) memakai FK gabungan ke indeks unik `(tenant_id, id)` pada `users`; entri audit tentang user ditulis di dalam `within_tenant` pada transaksi yang sama.

## Audit log

`audit_logs` memakai satu tabel untuk tenant dan platform. `tenant_id` kosong berarti tindakan platform, yang
tidak pernah terlihat dari scope tenant. Role `empatra_app` hanya boleh `SELECT` (baris tenant sendiri) dan
`INSERT`, tanpa `UPDATE` atau `DELETE`, sehingga jejak audit tidak bisa diubah oleh aplikasi. Policy insert hanya
meloloskan baris tenant aktif atau baris platform, jadi satu tenant tidak bisa menulis jejak tenant lain. Catat tindakan
sensitif dengan `AuditLog::record(...)` di dalam transaksi yang sama dengan perubahannya. Untuk tindakan
platform, login database aplikasi di production juga butuh hak `INSERT` pada `audit_logs`.

Baris platform dibaca Super Admin lewat kebijakan `audit_logs_platform_select`: baris tanpa tenant terbaca hanya selama
`app.scope = 'platform'`, yang diatur `AuditLog::within_platform_scope` untuk satu transaksi (`set_config(..., true)`).
Query yang lupa scope tidak membaca apa-apa, dan scope ini tidak pernah membuka baris milik tenant.

## Batasan yang perlu diketahui

- Superuser selalu melewati RLS, termasuk dengan `FORCE`. Lokal, `DATABASE_URL` memakai role `postgres`
  (superuser), jadi RLS hanya berlaku di dalam `within_tenant`. Itu cukup untuk development.
- **Syarat sebelum production:** aplikasi login sebagai role biasa, bukan superuser. Tata letak role dan
  perintah penyiapannya ada di `docs/database-production.md`.
- `within_tenant` yang bersarang memanggil `RESET ROLE` saat selesai, jadi jangan bersarangkan scope tenant
  berbeda.
