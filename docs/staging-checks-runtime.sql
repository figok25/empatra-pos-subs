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

-- ---------------------------------------------------------------------------------------------
-- Tabel bisnis (Phase 3). Data uji dibuat di dalam transaksi ini dan ikut dibatalkan di akhir.
-- Nama tabel: outlets, warehouses, categories, units, products, product_price_changes,
-- tenant_counters, suppliers, members, user_outlets.
-- ---------------------------------------------------------------------------------------------

\echo '== B10 data uji dua tenant sebagai empatra_runtime (harapan: INSERT 0 1 empat kali, lalu id dua tenant tercetak)'
insert into tenants (name, slug, status) values ('Probe A', 'probe-a', 'active') returning id as t1 \gset
insert into tenants (name, slug, status) values ('Probe B', 'probe-b', 'active') returning id as t2 \gset
insert into users (name, email, password, role, tenant_id) values ('Kasir A', 'probe-a@probe.invalid', 'x', 'cashier', :t1) returning id as u1 \gset
insert into users (name, email, password, role, tenant_id) values ('Kasir B', 'probe-b@probe.invalid', 'x', 'cashier', :t2) returning id as u2 \gset
\echo tenant A = :t1 , tenant B = :t2

\echo '== B11 sebagai role tenant dengan scope tenant A: isi satu baris di setiap tabel bisnis (harapan: tanpa galat)'
set local role empatra_app;
select set_config('app.tenant_id', :'t1', true);
insert into outlets (tenant_id, code, name) values (:t1, 'PA', 'Outlet A') returning id as o1 \gset
insert into warehouses (tenant_id, code, name) values (:t1, 'GA', 'Gudang A') returning id as w1 \gset
insert into categories (tenant_id, name) values (:t1, 'Kategori A');
insert into units (tenant_id, name, abbreviation) values (:t1, 'Pak', 'pak') returning id as un1 \gset
insert into suppliers (tenant_id, code, name) values (:t1, 'SUP-1', 'Supplier A');
insert into members (tenant_id, code, name, phone, joined_on) values (:t1, 'MBR-1', 'Member A', '0800000', current_date);
insert into tenant_counters (tenant_id, name) values (:t1, 'member');
insert into products (tenant_id, sku, name, unit_id, buy_price, sell_price) values (:t1, 'SKU-1', 'Produk A', :un1, 1, 2) returning id as p1 \gset
insert into stocks (tenant_id, warehouse_id, product_id, quantity) values (:t1, :w1, :p1, 5);
insert into stock_movements (tenant_id, warehouse_id, product_id, kind, quantity_change, quantity_after) values (:t1, :w1, :p1, 'opening', 5, 5);
insert into stock_adjustments (tenant_id, number, warehouse_id, reason) values (:t1, 'ADJ-2026-000001', :w1, 'opening') returning id as a1 \gset
insert into stock_adjustment_items (tenant_id, adjustment_id, product_id, quantity_change) values (:t1, :a1, :p1, 5);
insert into user_outlets (tenant_id, user_id, outlet_id) values (:t1, :u1, :o1);

\echo '== B12 isi tenant B dengan scope tenant B (harapan: tanpa galat)'
select set_config('app.tenant_id', :'t2', true);
insert into outlets (tenant_id, code, name) values (:t2, 'PB', 'Outlet B') returning id as o2 \gset
insert into warehouses (tenant_id, code, name) values (:t2, 'GB', 'Gudang B') returning id as w2 \gset
insert into user_outlets (tenant_id, user_id, outlet_id) values (:t2, :u2, :o2);

\echo '== B13 scope tenant A hanya melihat barisnya sendiri (harapan: satu baris, semua kolom = 1, outlet_tenant_b = 0)'
select set_config('app.tenant_id', :'t1', true);
select (select count(*) from outlets) as outlets, (select count(*) from warehouses) as warehouses,
       (select count(*) from categories) as categories, (select count(*) from units) as units,
       (select count(*) from products) as products, (select count(*) from suppliers) as suppliers,
       (select count(*) from members) as members, (select count(*) from tenant_counters) as counters,
       (select count(*) from user_outlets) as user_outlets,
       (select count(*) from stocks) as stocks, (select count(*) from stock_movements) as stock_movements,
       (select count(*) from stock_adjustments) as stock_adjustments, (select count(*) from stock_adjustment_items) as stock_adjustment_items,
       (select count(*) from outlets where tenant_id = :t2) as outlet_tenant_b;

\echo '== B14 menulis baris tenant B dengan scope tenant A harus ditolak (harapan: GALAT row-level security)'
savepoint s14;
insert into outlets (tenant_id, code, name) values (:t2, 'CURANG', 'Curang');
rollback to savepoint s14;

\echo '== B15 penugasan lintas tenant harus ditolak oleh kunci gabungan (harapan: dua GALAT foreign key)'
savepoint s15a;
insert into user_outlets (tenant_id, user_id, outlet_id) values (:t1, :u1, :o2);
rollback to savepoint s15a;
savepoint s15b;
insert into user_outlets (tenant_id, user_id, outlet_id) values (:t1, :u2, :o1);
rollback to savepoint s15b;

\echo '== B16 pasangan user dan outlet tidak boleh ganda (harapan: GALAT duplicate key)'
savepoint s16;
insert into user_outlets (tenant_id, user_id, outlet_id) values (:t1, :u1, :o1);
rollback to savepoint s16;

\echo '== B17 riwayat harga hanya tambah (harapan: dua GALAT permission denied for table product_price_changes)'
savepoint s17a;
update product_price_changes set tenant_id = tenant_id;
rollback to savepoint s17a;
savepoint s17b;
delete from product_price_changes;
rollback to savepoint s17b;

\echo '== B17a pembukuan stok: riwayat mutasi hanya tambah (harapan: dua GALAT permission denied for table stock_movements)'
savepoint s17c;
update stock_movements set note = 'x';
rollback to savepoint s17c;
savepoint s17d;
delete from stock_movements;
rollback to savepoint s17d;

\echo '== B17b saldo stok tidak boleh negatif (harapan: GALAT stocks_quantity_not_negative)'
savepoint s17e;
update stocks set quantity = -1;
rollback to savepoint s17e;

\echo '== B17c saldo tidak boleh menunjuk gudang tenant lain (harapan: GALAT foreign key)'
savepoint s17f;
insert into stocks (tenant_id, warehouse_id, product_id, quantity) values (:t1, :w2, :p1, 1);
rollback to savepoint s17f;

\echo '== B17d jenis mutasi dan tanda dijaga database (harapan: dua GALAT check constraint stock_movements_valid)'
savepoint s17g;
insert into stock_movements (tenant_id, warehouse_id, product_id, kind, quantity_change, quantity_after) values (:t1, :w1, :p1, 'gift', 1, 6);
rollback to savepoint s17g;
savepoint s17h;
insert into stock_movements (tenant_id, warehouse_id, product_id, kind, quantity_change, quantity_after) values (:t1, :w1, :p1, 'sale', 0, 5);
rollback to savepoint s17h;

\echo '== B17e penyesuaian stok: dokumen dan itemnya hanya tambah, nomor unik per tenant (harapan: empat GALAT permission denied, lalu GALAT unik stock_adjustments_tenant_id_number_unique)'
savepoint s17i;
update stock_adjustments set note = 'x';
rollback to savepoint s17i;
savepoint s17j;
delete from stock_adjustments;
rollback to savepoint s17j;
savepoint s17k;
update stock_adjustment_items set quantity_change = 1;
rollback to savepoint s17k;
savepoint s17l;
delete from stock_adjustment_items;
rollback to savepoint s17l;
savepoint s17m;
insert into stock_adjustments (tenant_id, number, warehouse_id, reason) values (:t1, 'ADJ-2026-000001', :w1, 'count');
rollback to savepoint s17m;

\echo '== B18 role tenant tidak boleh membaca users (harapan: GALAT permission denied for table users)'
savepoint s18;
select count(*) from users;
rollback to savepoint s18;

\echo '== B19 role tenant tanpa scope (lupa within_tenant): kosong dan tidak bisa menulis (harapan: semua 0, lalu GALAT row-level security)'
select set_config('app.tenant_id', '', true);
select (select count(*) from outlets) as outlets, (select count(*) from warehouses) as warehouses,
       (select count(*) from categories) as categories, (select count(*) from units) as units,
       (select count(*) from products) as products, (select count(*) from suppliers) as suppliers,
       (select count(*) from members) as members, (select count(*) from tenant_counters) as counters,
       (select count(*) from user_outlets) as user_outlets,
       (select count(*) from stocks) as stocks, (select count(*) from stock_movements) as stock_movements,
       (select count(*) from stock_adjustments) as stock_adjustments, (select count(*) from stock_adjustment_items) as stock_adjustment_items;
savepoint s19;
insert into outlets (tenant_id, code, name) values (:t1, 'TANPASCOPE', 'Tanpa scope');
rollback to savepoint s19;

\echo '== B20 empatra_runtime di luar within_tenant juga melihat nol baris bisnis (harapan: semua 0, termasuk tabel yang barusan terisi)'
reset role;
select (select count(*) from outlets) as outlets, (select count(*) from warehouses) as warehouses,
       (select count(*) from categories) as categories, (select count(*) from units) as units,
       (select count(*) from products) as products, (select count(*) from suppliers) as suppliers,
       (select count(*) from members) as members, (select count(*) from tenant_counters) as counters,
       (select count(*) from user_outlets) as user_outlets,
       (select count(*) from stocks) as stocks, (select count(*) from stock_movements) as stock_movements,
       (select count(*) from stock_adjustments) as stock_adjustments, (select count(*) from stock_adjustment_items) as stock_adjustment_items;

\echo '== B21 users tanpa RLS: aplikasi menyaring tenant sendiri (harapan: UPDATE 1, UPDATE 0, lalu tenant A aktif=0 dan tenant B aktif=1)'
update users set deactivated_at = now() where id = :u1 and tenant_id = :t1 and role = 'cashier';
update users set deactivated_at = now() where id = :u2 and tenant_id = :t1 and role = 'cashier';
select tenant_id, count(*) filter (where deactivated_at is null) as active_users
from users where tenant_id in (:t1, :t2) group by tenant_id order by tenant_id;

\echo '== B22 D96: empatra_runtime sendiri tidak boleh mengubah atau menghapus tabel tambah-saja, juga di luar within_tenant (harapan: enam GALAT permission denied for table product_price_changes / stock_movements / stock_adjustments / stock_adjustment_items)'
savepoint s22a;
update product_price_changes set tenant_id = tenant_id;
rollback to savepoint s22a;
savepoint s22b;
delete from product_price_changes;
rollback to savepoint s22b;
savepoint s22c;
update stock_movements set note = 'x';
rollback to savepoint s22c;
savepoint s22d;
delete from stock_movements;
rollback to savepoint s22d;
savepoint s22e;
update stock_adjustments set note = 'x';
rollback to savepoint s22e;
savepoint s22f;
delete from stock_adjustment_items;
rollback to savepoint s22f;

rollback;
