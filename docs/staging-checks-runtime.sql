-- Pemeriksaan database staging, bagian role runtime.
-- Jalankan sebagai empatra_runtime, yaitu role yang dipakai aplikasi:
--   psql "postgres://empatra_runtime:...@host/empatra" -f docs/staging-checks-runtime.sql
-- Semuanya berada dalam satu transaksi yang dibatalkan di akhir; tidak ada data yang berubah.
-- Pernyataan yang memang harus gagal dibungkus savepoint, jadi GALAT yang dicetak di bawah blok
-- berlabel "harus ditolak" adalah hasil yang diharapkan. Kirim seluruh keluarannya.

\set ON_ERROR_STOP off
\pset pager off
begin;

\echo '== B1 identitas (harapan: empatra_runtime | f | f)'
select current_user as who,
       (select rolsuper from pg_roles where rolname = current_user) as super,
       (select rolbypassrls from pg_roles where rolname = current_user) as bypassrls;

\echo '== B2 tanpa scope audit_logs tampak kosong (harapan: 0)'
select count(*) as visible_rows from audit_logs;

\echo '== B3 scope platform: hanya baris platform (harapan: platform_rows = A9, tenant_rows_visible = 0)'
select set_config('app.scope', 'platform', true);
select count(*) as platform_rows, count(*) filter (where tenant_id is not null) as tenant_rows_visible from audit_logs;
select set_config('app.scope', '', true);

\echo '== B4 baris platform boleh ditambah (harapan: INSERT 0 1)'
savepoint s4;
insert into audit_logs (tenant_id, actor_id, action, subject_type, subject_id, details, created_at)
values (null, null, 'smoke.probe', 'probe', 0, '{}'::jsonb, now());
rollback to savepoint s4;

\echo '== B5 baris tenant di luar scope harus ditolak (harapan: GALAT row-level security)'
savepoint s5;
insert into audit_logs (tenant_id, actor_id, action, subject_type, subject_id, details, created_at)
values (1, null, 'smoke.probe', 'probe', 0, '{}'::jsonb, now());
rollback to savepoint s5;

\echo '== B6 audit tidak bisa diubah atau dihapus (harapan: UPDATE 0, DELETE 0, lalu jumlah baris tidak berubah)'
select set_config('app.scope', 'platform', true);
select count(*) as before_rows from audit_logs;
update audit_logs set action = action;
delete from audit_logs;
select count(*) as after_rows from audit_logs;
select set_config('app.scope', '', true);

\echo '== B7 role tenant tidak boleh membaca tabel platform (harapan: GALAT permission denied for table invoices)'
savepoint s7;
set local role empatra_app;
select count(*) from invoices;
rollback to savepoint s7;

\echo '== B8 role tenant tanpa scope tidak melihat audit (harapan: 0)'
savepoint s8;
set local role empatra_app;
select count(*) as visible_rows from audit_logs;
rollback to savepoint s8;

\echo '== B9 role runtime membaca tabel platform dan antrean tanpa galat (harapan: satu baris angka, failed_jobs = 0)'
select (select count(*) from plans) as plans,
       (select count(*) from tenants) as tenants,
       (select count(*) from users) as users,
       (select count(*) from subscriptions) as subscriptions,
       (select count(*) from invoices) as invoices,
       (select count(*) from platform_payments) as payments,
       (select count(*) from platform_settings) as settings,
       (select count(*) from jobs) as jobs,
       (select count(*) from failed_jobs) as failed_jobs;

rollback;
