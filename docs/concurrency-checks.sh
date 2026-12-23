#!/usr/bin/env bash
# Pemeriksaan kunci baris stok dengan dua sesi PostgreSQL sungguhan (patch 4.1).
#
# Test Rust berjalan dalam satu transaksi yang tidak pernah di-commit, jadi tidak bisa memakai dua koneksi. Skrip ini
# membuktikan pola kunci yang dipakai `post_stock_changes` langsung di database, bukan aksi Rust-nya sendiri:
#   C1 dua sesi menjual stok terakhir: yang kedua menunggu, lalu melihat nol (dan CHECK menolak bila tetap dikurangi);
#   C2 dua dokumen dengan item terbalik urutannya, dikunci berurut menurut id: selesai tanpa deadlock;
#   C3 kontrol: kunci dengan urutan terbalik memang deadlock (bukti bahwa C2 tidak lolos secara kebetulan);
#   C4 pengiriman stok memegang kunci bersama pada gudang: penonaktifan (kunci eksklusif) menunggu, lalu melihat stoknya;
#   C5 nomor dokumen: sesi kedua menunggu penghitung, dan bila sesi pertama batal, nomornya dipakai sesi kedua (tanpa lubang);
#   C6 kunci idempotensi penjualan (patch 4.5): dua permintaan dengan kunci yang sama bergantian lewat kunci penasihat, dan
#      tanpa kunci itu yang kedua baru gagal di indeks unik.
#
# Jalankan sebagai empatra_runtime pada database staging (atau sandbox) yang sudah dimigrasi. Tenant uji dibuat dan dihapus
# lewat koneksi pemilik database, karena empatra_runtime tidak boleh menyentuh tabel `tenants`, jadi sambungan pemilik
# diberikan lewat PROBE_ADMIN_URL:
#   PROBE_ADMIN_URL="postgres://empatra_owner:...@host/empatra" \
#     bash docs/concurrency-checks.sh "postgres://empatra_runtime:...@host/empatra"
# Data uji (satu tenant "conc-probe") dibuat dan dihapus lagi oleh skrip ini; yang bersisa hanya bila skrip terhenti.
set -u
URL="${1:?usage: concurrency-checks.sh <runtime-url>}"
ADMIN_URL="${PROBE_ADMIN_URL:?set PROBE_ADMIN_URL to database owner connection}"

q() { psql "$URL" -v ON_ERROR_STOP=1 -qAt "$@"; }
admin_q() { psql "$ADMIN_URL" -v ON_ERROR_STOP=1 -qAt "$@"; }

T=$(admin_q -c "insert into tenants (name, slug, status) values ('Conc probe', 'conc-probe', 'active') returning id")
scope() { echo "set local role empatra_app; select set_config('app.tenant_id', '$T', true);"; }

cleanup() {
  q -c "begin; $(scope)
        delete from tenant_counters;
        delete from sales;
        delete from stocks;
        delete from products;
        delete from units;
        delete from outlets;
        delete from warehouses;
        commit;" >/dev/null 2>&1

  admin_q -c "delete from tenants where id = $T;" >/dev/null 2>&1
}
trap cleanup EXIT

q >/dev/null <<SQL
begin; $(scope)
insert into warehouses (tenant_id, code, name) values ($T, 'W1', 'W1');
insert into units (tenant_id, name, abbreviation) values ($T, 'Pcs', 'pcs');
commit;
SQL
W=$(q -c "begin; $(scope) select id from warehouses; commit;" | tail -1)
U=$(q -c "begin; $(scope) select id from units; commit;" | tail -1)
q >/dev/null <<SQL
begin; $(scope)
insert into products (tenant_id, sku, name, unit_id, buy_price, sell_price) values ($T, 'P1', 'P1', $U, 1, 2), ($T, 'P2', 'P2', $U, 1, 2);
commit;
SQL
P1=$(q -c "begin; $(scope) select id from products where sku='P1'; commit;" | tail -1)
P2=$(q -c "begin; $(scope) select id from products where sku='P2'; commit;" | tail -1)
q >/dev/null <<SQL
begin; $(scope)
insert into stocks (tenant_id, warehouse_id, product_id, quantity) values ($T, $W, $P1, 1), ($T, $W, $P2, 5);
commit;
SQL

now_ms() { date +%s%3N; }

echo "== C1 dua sesi menjual stok terakhir (harapan: sesi B menunggu >= 1500 ms, lalu melihat 0 dan tidak mengurangi)"
( q -c "begin; $(scope)
        select quantity from stocks where product_id = $P1 for update;
        select pg_sleep(2);
        update stocks set quantity = quantity - 1 where product_id = $P1;
        commit;" >/dev/null ) &
sleep 0.5
START=$(now_ms)
SEEN=$(q -c "begin; $(scope) select quantity from stocks where product_id = $P1 for update; commit;" | tail -1)
WAITED=$(( $(now_ms) - START ))
wait
echo "sesi B menunggu ${WAITED} ms dan melihat ${SEEN} (harapan: >= 1500 dan 0.000)"
echo "pengurangan nekat oleh sesi B ditolak CHECK (harapan: GALAT stocks_quantity_not_negative):"
q -c "begin; $(scope) update stocks set quantity = quantity - 1 where product_id = $P1; commit;" 2>&1 | grep -o 'stocks_quantity_not_negative' | head -1

echo "== C2 dua dokumen, item terbalik, kunci berurut menurut id (harapan: keduanya selesai, tanpa deadlock)"
( q -c "begin; $(scope)
        select 1 from stocks where product_id in ($P1,$P2) order by product_id for update;
        select pg_sleep(1); update stocks set quantity = quantity + 1 where product_id in ($P1,$P2); commit;" >/dev/null 2>/tmp/c2a.err; echo "A=$?" ) &
( q -c "begin; $(scope)
        select 1 from stocks where product_id in ($P2,$P1) order by product_id for update;
        select pg_sleep(1); update stocks set quantity = quantity + 1 where product_id in ($P2,$P1); commit;" >/dev/null 2>/tmp/c2b.err; echo "B=$?" ) &
wait
grep -l deadlock /tmp/c2a.err /tmp/c2b.err 2>/dev/null || echo "tidak ada deadlock"

echo "== C3 kontrol: kunci dengan urutan terbalik (harapan: satu sesi kena 'deadlock detected')"
( q -c "begin; $(scope)
        select 1 from stocks where product_id = $P1 for update; select pg_sleep(1);
        select 1 from stocks where product_id = $P2 for update; commit;" >/dev/null 2>/tmp/c3a.err ) &
( q -c "begin; $(scope)
        select 1 from stocks where product_id = $P2 for update; select pg_sleep(1);
        select 1 from stocks where product_id = $P1 for update; commit;" >/dev/null 2>/tmp/c3b.err ) &
wait
grep -ho 'deadlock detected' /tmp/c3a.err /tmp/c3b.err | head -1

echo "== C4 kunci bersama gudang lawan penonaktifan (harapan: sesi B menunggu >= 1500 ms, lalu melihat stok > 0)"
( q -c "begin; $(scope)
        select is_active from warehouses where id = $W for share;
        select pg_sleep(2);
        update stocks set quantity = quantity + 1 where product_id = $P2; commit;" >/dev/null ) &
sleep 0.5
START=$(now_ms)
HOLDS=$(q -c "begin; $(scope)
              select id from warehouses where id = $W for update;
              select count(*) filter (where quantity > 0) from stocks where warehouse_id = $W; commit;" | tail -1)
WAITED=$(( $(now_ms) - START ))
wait
echo "sesi B menunggu ${WAITED} ms dan melihat ${HOLDS} saldo > 0 (harapan: >= 1500 dan 1 atau lebih)"

echo "== C5 nomor dokumen: penghitung terkunci sampai commit, nomor sesi yang batal dipakai sesi berikutnya (harapan: sesi A mendapat 1 lalu batal; sesi B menunggu >= 1500 ms dan mendapat 1)"
COUNTER="insert into tenant_counters (tenant_id, name, last_value) values ($T, 'adjustment-2099', 1) on conflict (tenant_id, name) do update set last_value = tenant_counters.last_value + 1, updated_at = now() returning last_value"
( q -c "begin; $(scope) $COUNTER; select pg_sleep(2); rollback;" | grep -E '^[0-9]+$' | sed -n 2p | sed 's/^/sesi A mendapat /' ) &
sleep 0.5
START=$(now_ms)
GOT=$(q -c "begin; $(scope) $COUNTER; commit;" | grep -E '^[0-9]+$' | tail -1)
WAITED=$(( $(now_ms) - START ))
wait
echo "sesi B menunggu ${WAITED} ms dan mendapat ${GOT} (harapan: >= 1500 dan 1)"

echo "== C6 kunci idempotensi penjualan: dua permintaan dengan kunci sama bergantian (harapan: sesi B menunggu >= 1500 ms, lalu melihat 1 penjualan dan tidak menambah)"
q >/dev/null <<SQL
begin; $(scope)
insert into outlets (tenant_id, code, name) values ($T, 'O1', 'O1');
commit;
SQL
O=$(q -c "begin; $(scope) select id from outlets; commit;" | tail -1)
KEY1="conc-key-0000000001"
KEY2="conc-key-0000000002"
sale_sql() { echo "insert into sales (tenant_id, number, idempotency_key, outlet_id, warehouse_id, total, created_at, updated_at) values ($T, '$1', '$2', $O, $W, 100, now(), now());"; }
LOCKSQL="select pg_advisory_xact_lock(hashtext('sale:$T:$KEY1'));"
( q -c "begin; $(scope) $LOCKSQL select pg_sleep(2); $(sale_sql SAL-C-1 $KEY1) commit;" >/dev/null ) &
sleep 0.5
START=$(now_ms)
SEEN=$(q -c "begin; $(scope) $LOCKSQL select count(*) from sales where idempotency_key = '$KEY1'; commit;" | grep -E '^[0-9]+$' | tail -1)
WAITED=$(( $(now_ms) - START ))
wait
echo "sesi B menunggu ${WAITED} ms dan melihat ${SEEN} penjualan dengan kunci itu (harapan: >= 1500 dan 1)"

echo "== C6b kontrol: tanpa kunci penasihat sesi B tidak melihat apa-apa dan INSERT-nya baru gagal di indeks unik (harapan: 0, lalu GALAT sales_tenant_id_idempotency_key_unique)"
( q -c "begin; $(scope) $(sale_sql SAL-C-2 $KEY2) select pg_sleep(2); commit;" >/dev/null ) &
sleep 0.5
SEEN=$(q -c "begin; $(scope) select count(*) from sales where idempotency_key = '$KEY2'; commit;" | grep -E '^[0-9]+$' | tail -1)
echo "sesi B melihat ${SEEN} penjualan sebelum sesi A commit (harapan: 0)"
q -c "begin; $(scope) $(sale_sql SAL-C-3 $KEY2) commit;" 2>&1 | grep -o 'sales_tenant_id_idempotency_key_unique' | head -1
wait
