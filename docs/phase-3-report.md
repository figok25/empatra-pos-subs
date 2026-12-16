# Laporan Phase 3 — Master Data

Status: **sedang berjalan** (dimulai 16 Desember 2026). Aturan kerja antar-sesi ada di `docs/phase-0-report.md` bagian 7.
Rencana ada di `docs/phase-3-proposal.md`. Kalau ada konflik, bagian "Keputusan" di sini mengalahkan usulan dan blueprint v1.

## 1. Patch yang sudah dibuat

| # | Isi | Berkas utama |
|---|---|---|
| 3.1 | Pola tabel tenant (`tenant_table::secure`), komponen daftar berhalaman (`Pagination`, `ListSearch`, `listUrl`, `StatusNotice`), layanan batas paket (`PlanLimits`), dan Outlet (daftar, tambah, ubah, aktifkan, nonaktifkan) | `src/tenant_table.rs`; migrasi `create_outlets_table`; `src/models/outlet.rs`; `src/actions/plan_limits.rs`, `outlets.rs`; `handlers/outlets.rs`, `outlet_activation.rs`, `tenant_context.rs`; `pages/admin/outlets/`; `tests/outlets.rs` |

Jumlah test setelah patch 3.1: 212 (197 ditambah 15 di `outlets.rs`).

## 2. Keputusan

Pemilik menyetujui ("setuju") 16 keputusan pada 16 Desember 2026: 13 butir bagian 4 usulan dengan perubahan di bawah, ditambah
butir 14 sampai 16.

- **D45 Pola tabel tenant.** Migrasi tabel bisnis memanggil `tenant_table::secure` (RLS dipaksa, kebijakan, indeks unik
  `(tenant_id, id)`, hak `empatra_app`). Anak memakai FK gabungan `(tenant_id, x_id)`, karena Postgres tidak menerapkan RLS pada
  pemeriksaan FK. Helper tinggal di `src/`, bukan `database/migrations`.
- **D46 Tanpa hapus.** Outlet (dan master lain nanti) dinonaktifkan, tidak dihapus. Nonaktif tidak dihitung ke batas paket.
- **D47 Batas paket.** `PlanLimits::of(tenant_id)` membaca langganan terbaru yang tidak dibatalkan (`Subscription::latest_for`,
  yang juga dipakai `TenantAccess::of`), bukan tabel `plans`. Menambah atau mengaktifkan ulang dihitung dari baris aktif, di bawah
  `lock_tenant`. Tenant yang turun paket menyimpan datanya tetapi tidak bisa menambah atau mengaktifkan sampai di bawah batas;
  mengubah dan menonaktifkan tetap boleh.
- **D48 Urutan kunci.** `db::transaction { lock_tenant; PlanLimits; within_tenant { hitung, periksa, simpan } }`. Kunci di luar
  scope karena `empatra_app` tidak punya hak atas `tenants` (dibuktikan test). Transaksi bersarang menjadi savepoint.
- **D49 Keunikan kode di aksi.** `unique(...)` pada `#[validate]` berjalan di luar scope dan di produksi selalu lolos, jadi kode
  diperiksa di aksi di dalam scope (galat 422 "Kode outlet sudah dipakai outlet lain."), dengan indeks unik database sebagai
  pengaman terakhir.
- **D50 Rute memakai id mentah.** `Params<u64>` lalu `Outlet::find` di dalam `within_tenant`; milik tenant lain adalah 404.
- **D51 Audit.** Hanya aktifkan dan nonaktifkan outlet (`outlet.activated`, `outlet.deactivated`). Tambah dan ubah tidak
  diaudit. Menekan tombol yang sudah berlaku tidak mengubah apa pun dan tidak menulis audit.
- **D52 Hak akses.** Rute Master memakai `Needs::Operations`: tenant yang langganannya habis lewat masa tenggang melihat 402 dan
  hanya bisa membuka Tagihan.
- **D53 Login kasir tetap email.** Alamat boleh karangan tetapi unik di seluruh platform (berlaku di patch 3.6).
- **D54 Job tenant.** Pemblokiran job untuk tenant ditangguhkan ditunda ke Phase 4 (daftar uji akhir no. 12).

## 3. Cara memverifikasi di Windows

```powershell
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --no-fail-fast
npm ci; npm run check:fix; npm run types:check; npm run check
laravel migrate        # database berisi: hanya satu migrasi baru
```

## 4. Belum terbukti

- Dua permintaan serentak (klik ganda): kunci `lock_tenant` hanya terbukti lewat alur satu koneksi (daftar uji akhir no. 10).
- Halaman Outlet dengan role `empatra_runtime` sungguhan; test memakai `SET LOCAL ROLE empatra_app` di dalam transaksi
  (daftar uji akhir no. 11).
- Tampilan di browser belum dilihat siapa pun; hanya lolos `tsc` dan lint.
