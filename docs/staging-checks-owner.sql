-- Pemeriksaan database staging, bagian pemilik.
-- Jalankan sebagai empatra_owner (atau superuser):
--   psql "postgres://empatra_owner:...@host/empatra" -f docs/staging-checks-owner.sql
-- Tiap blok mencetak judul dan nilai harapannya. Kirim seluruh keluarannya.

\pset pager off
\echo '== A1 role (harapan: empatra_app login=f; empatra_owner super=f; empatra_runtime super=f bypassrls=f inherit=f login=t)'
select rolname, rolsuper as super, rolbypassrls as bypassrls, rolinherit as inherit, rolcanlogin as login
from pg_roles where rolname like 'empatra%' order by rolname;

\echo '== A2 keanggotaan (harapan: satu baris, empatra_runtime | empatra_app)'
select m.rolname as member, g.rolname as role
from pg_auth_members am
join pg_roles m on m.oid = am.member
join pg_roles g on g.oid = am.roleid
where g.rolname = 'empatra_app';

\echo '== A3 tabel dengan RLS (harapan: 23 baris, semuanya rls=t force=t: audit_logs, categories, expense_categories, expenses, members, outlets, product_price_changes, products, purchase_items, purchase_payments, purchases, sale_items, sale_payments, sales, stock_adjustment_items, stock_adjustments, stock_movements, stocks, suppliers, tenant_counters, units, user_outlets, warehouses)'
select relname, relrowsecurity as rls, relforcerowsecurity as force
from pg_class
where relkind = 'r' and relnamespace = 'public'::regnamespace and (relrowsecurity or relforcerowsecurity)
order by relname;

\echo '== A4 kebijakan (harapan: 25 baris: tiga kebijakan audit_logs (audit_logs_insert INSERT, audit_logs_platform_select SELECT, audit_logs_select SELECT) dan tenant_isolation ALL pada dua puluh dua tabel bisnis)'
select tablename, policyname, cmd from pg_policies order by tablename, policyname;

\echo '== A5 hak empatra_app (harapan: audit_logs, product_price_changes, stock_movements, stock_adjustments dan stock_adjustment_items hanya INSERT,SELECT; delapan belas tabel bisnis lain, termasuk stocks, expenses, expense_categories, purchases, purchase_items, purchase_payments, sales, sale_items dan sale_payments, DELETE,INSERT,SELECT,UPDATE; tidak ada tabel lain, terutama bukan users atau tabel platform)'
select table_name, string_agg(privilege_type, ',' order by privilege_type) as privileges
from information_schema.role_table_grants
where grantee = 'empatra_app'
group by table_name order by table_name;

\echo '== A6 hak empatra_runtime pada tabel aplikasi (harapan, hanya pada database yang tabelnya dibuat oleh empatra_owner sehingga ALTER DEFAULT PRIVILEGES berlaku: DELETE,INSERT,SELECT,UPDATE untuk semua tabel di bawah, kecuali product_price_changes, stock_movements, stock_adjustments dan stock_adjustment_items yang hanya INSERT,SELECT: D96 mencabut UPDATE dan DELETE)'
select table_name, string_agg(privilege_type, ',' order by privilege_type) as privileges
from information_schema.role_table_grants
where grantee = 'empatra_runtime' and table_name in
  ('audit_logs','users','tenants','plans','subscriptions','invoices','invoice_counters','platform_payments','platform_settings','jobs','failed_jobs','sessions','cache',
   'outlets','warehouses','categories','units','products','product_price_changes','stocks','stock_movements','stock_adjustments','stock_adjustment_items','tenant_counters','suppliers','members','user_outlets','expense_categories','expenses','purchases','purchase_items','purchase_payments','sales','sale_items','sale_payments')
group by table_name order by table_name;

\echo '== A7 indeks pengaman (harapan: tiga baris)'
select indexname from pg_indexes
where indexname in ('subscriptions_one_open_per_tenant', 'platform_payments_one_open_per_invoice', 'invoices_number_unique')
order by indexname;

\echo '== A8 jumlah migrasi (harapan: 42 setelah patch 4.6b; tambah satu per migrasi baru)'
select count(*) as migrations from migrations;

\echo '== A9 jumlah baris audit platform, untuk dibandingkan dengan B3 (catat angkanya)'
\echo '   (pemilik pun tunduk pada RLS yang dipaksa; tanpa scope platform angkanya selalu 0)'
begin;
select set_config('app.scope', 'platform', true);
select count(*) as platform_rows from audit_logs;
rollback;

\echo '== A10 bukti tersangkut (harapan: kosong)'
select p.id as payment_id, p.status as payment, i.number, i.status as invoice
from platform_payments p join invoices i on i.id = p.invoice_id
where p.status = 'submitted' and i.status <> 'unpaid';

\echo '== A11 lebih dari satu invoice belum dibayar per tenant (harapan: kosong; data lama boleh ada, catat)'
select tenant_id, count(*) as unpaid from invoices where status = 'unpaid' group by tenant_id having count(*) > 1;

\echo '== A12 lebih dari satu subscription terbuka per tenant (harapan: kosong)'
select tenant_id, count(*) as open_subscriptions from subscriptions
where status in ('trialing', 'active') group by tenant_id having count(*) > 1;

\echo '== A13 bukti terverifikasi tetapi invoice belum lunas (harapan: kosong)'
select p.id as payment_id, i.number, i.status as invoice
from platform_payments p join invoices i on i.id = p.invoice_id
where p.status = 'verified' and i.status <> 'paid';

\echo '== A14 antrean (harapan: failed_jobs = 0)'
select (select count(*) from jobs) as jobs_waiting, (select count(*) from failed_jobs) as failed_jobs;

\echo '== A15 tabel ber-kolom tenant_id tanpa RLS (harapan: tepat empat baris: invoices, platform_payments, subscriptions, users; tabel lain berarti lupa tenant_table::secure)'
select c.table_name
from information_schema.columns c
join pg_class k on k.relname = c.table_name and k.relnamespace = 'public'::regnamespace and k.relkind = 'r'
where c.table_schema = 'public' and c.column_name = 'tenant_id' and not k.relrowsecurity
order by c.table_name;

\echo '== A16 indeks (tenant_id, id) sasaran kunci gabungan (harapan: 23 baris: dua puluh dua tabel bisnis dan users_tenant_id_id_unique)'
select indexname from pg_indexes where schemaname = 'public' and indexname like '%tenant_id_id_unique' order by indexname;

\echo '== A17 kunci asing gabungan dua kolom (harapan: dua puluh enam baris: expenses>expense_categories, expenses>outlets, outlets>warehouses, product_price_changes>products, products>categories, products>units, purchase_items>products, purchase_items>purchases, purchase_payments>purchases, purchases>suppliers, purchases>warehouses, sale_items>products, sale_items>sales, sale_payments>sales, sales>members, sales>outlets, sales>warehouses, stock_adjustment_items>products, stock_adjustment_items>stock_adjustments, stock_adjustments>warehouses, stock_movements>products, stock_movements>warehouses, stocks>products, stocks>warehouses, user_outlets>outlets, user_outlets>users)'
select conrelid::regclass as child, confrelid::regclass as parent
from pg_constraint where contype = 'f' and array_length(conkey, 1) = 2 order by 1, 2;
