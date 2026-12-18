# Laporan Phase 3 — Master Data

Status: **selesai** pada patch 3.7 (dimulai 16 Desember 2026, ditutup 18 Desember 2026). Yang belum terbukti ada di bagian 4 dan
`docs/final-test-checklist.md`; pembukaan Phase 4 menunggu keputusan pemilik atas `docs/phase-4-proposal.md` dan, disarankan, hasil
uji staging bagian A15 sampai A17, B10 sampai B21, dan E di `docs/staging-smoke-test.md`. Aturan kerja antar-sesi ada di `docs/phase-0-report.md` bagian 7.
Rencana ada di `docs/phase-3-proposal.md`. Kalau ada konflik, bagian "Keputusan" di sini mengalahkan usulan dan blueprint v1.

## 1. Patch yang sudah dibuat

| # | Isi | Berkas utama |
|---|---|---|
| 3.1 | Pola tabel tenant (`tenant_table::secure`), komponen daftar berhalaman (`Pagination`, `ListSearch`, `listUrl`, `StatusNotice`), layanan batas paket (`PlanLimits`), dan Outlet (daftar, tambah, ubah, aktifkan, nonaktifkan) | `src/tenant_table.rs`; migrasi `create_outlets_table`; `src/models/outlet.rs`; `src/actions/plan_limits.rs`, `outlets.rs`; `handlers/outlets.rs`, `outlet_activation.rs`, `tenant_context.rs`; `pages/admin/outlets/`; `tests/outlets.rs` |

| 3.2 | Gudang (daftar, tambah, ubah, aktifkan, nonaktifkan) dan gudang default outlet lewat FK gabungan | migrasi `create_warehouses_table`, `add_default_warehouse_to_outlets_table`; `src/models/warehouse.rs`; `actions/warehouses.rs`; `handlers/warehouses.rs`, `warehouse_activation.rs`; `pages/admin/warehouses/`; `tests/warehouses.rs` |
| 3.3 | Kategori dan Satuan (daftar, tambah, ubah, aktifkan, nonaktifkan) | migrasi `create_categories_table`, `create_units_table`; `models/category.rs`, `unit.rs`; `actions/categories.rs`, `units.rs`, `unique_text.rs`; `handlers/categories.rs`, `units.rs` dan `*_activation.rs`; `pages/admin/categories/`, `units/`; `tests/categories_and_units.rs` |
| 3.4 | Produk (SKU, barcode, kategori, satuan, harga beli dan jual, stok minimum), batas `max_products`, riwayat harga | migrasi `create_products_table`, `create_product_price_changes_table`; `tenant_table::secure_append_only`; `models/product.rs`; `actions/products.rs`; `handlers/products.rs`, `product_activation.rs`; `pages/admin/products/`; `tests/products.rs` |
| 3.5 | Supplier dan Member, kode otomatis (`tenant_counters`), fitur Member mengikuti paket | migrasi `create_tenant_counters_table`, `create_suppliers_table`, `create_members_table`; `models/supplier.rs`, `member.rs`; `actions/numbered_code.rs`, `suppliers.rs`, `members.rs`; `handlers/suppliers.rs`, `members.rs` dan `*_activation.rs`; `middleware/feature_gate.rs`; `pages/admin/suppliers/`, `members/`; `tests/suppliers_and_members.rs` |
| 3.6 | Akun kasir dan penugasan outlet: tambah, ubah, aktifkan dan nonaktifkan, atur ulang sandi; login menolak user nonaktif dan sesi yang sedang berjalan berakhir; panel `/kasir` menampilkan outlet yang ditugaskan | migrasi `add_deactivation_to_users_table`, `create_user_outlets_table`; `models/user_outlet.rs`; `actions/cashiers.rs`; `handlers/cashiers.rs`, `cashier_activation.rs`, `cashier_passwords.rs`; `handlers/auth.rs`, `middleware/tenant_resolve.rs`, `handlers/areas.rs`; `pages/admin/cashiers/`, `components/CashierForm.tsx`; `tests/cashiers.rs` |
| 3.7 | Penutup Phase 3 (dokumen saja): laporan ini, perluasan runbook staging untuk tabel bisnis (A3 sampai A8 diperbarui, A15 sampai A17, B10 sampai B21, bagian E), `docs/phase-4-proposal.md` | `docs/staging-checks-owner.sql`, `staging-checks-runtime.sql`, `staging-smoke-test.md`, `database-production.md`, `final-test-checklist.md`, `phase-4-proposal.md` |

Jumlah test: 212 setelah patch 3.1 (197 ditambah 15 di `outlets.rs`), 226 setelah patch 3.2 (14 di `warehouses.rs`), 240 setelah patch 3.3 (14 di `categories_and_units.rs`), 257 setelah patch 3.4 (17 di `products.rs`), 272 setelah patch 3.5 (15 di `suppliers_and_members.rs`). 287 setelah patch 3.6 (15 di `cashiers.rs`), terkonfirmasi di Windows pemilik pada 18 Desember 2026 (287 lulus, 0 gagal). Patch 3.7 tidak mengubah kode, jadi jumlahnya tetap 287.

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
- **D55 Gudang milik tenant dan tanpa batas paket.** Gudang bukan milik outlet. Phase 3 tidak membatasi jumlah gudang;
  kolom `max_warehouses` ditambahkan nanti bersama keputusan harga paket (tabel `plans` dan `subscriptions` tidak berubah).
- **D56 Gudang default tidak pernah nonaktif.** `outlets.default_warehouse_id` (opsional) memakai FK gabungan
  `(tenant_id, default_warehouse_id) -> warehouses (tenant_id, id)`; pemakaian pertama pola D45. Memilih gudang default
  hanya boleh gudang aktif milik tenant sendiri (422 "Gudang default tidak ditemukan atau sudah tidak aktif."). Menonaktifkan
  gudang yang masih jadi default outlet mana pun (aktif atau tidak) ditolak (409), dengan nama paling banyak tiga outlet dan
  "dan N outlet lain". Dua aturan itu diperiksa di bawah `lock_tenant` yang sama, jadi tidak bisa berselisih.
- **D57 Audit gudang.** Hanya `warehouse.activated` dan `warehouse.deactivated`, seperti outlet (D51).
- **D58 Daftar outlet** membawa nama gudang default untuk baris di halaman itu saja (satu query `is_in`), bukan semua gudang.
- **D59 Kategori datar.** Tanpa induk (satu kategori utama per produk, blueprint 4.2 B). Nama wajib dan unik per tenant tanpa
  membedakan huruf besar kecil; kode opsional, huruf besar, unik per tenant bila diisi (banyak kategori tanpa kode boleh).
- **D60 Satuan sederhana.** Nama dan singkatan, masing-masing unik per tenant tanpa membedakan huruf ("Kg" sama dengan
  "kg"). Tanpa konversi satuan (keputusan 10 usulan). Kategori dan satuan tidak dibatasi paket.
- **D61 Keunikan tanpa membedakan huruf.** `unique` pada `#[validate]` tidak dipakai (D49). Aksi bertanya lewat
  `unique_text::taken` (`lower(...)`, di dalam `within_tenant`, di bawah `lock_tenant`), dan indeks unik fungsional
  `(tenant_id, lower(...))` menjadi penjaga terakhir.
- **D62 Nonaktif tidak diblokir.** Kategori atau satuan yang nonaktif tetap melekat pada produk yang sudah memakainya, tetapi
  tidak bisa dipilih untuk produk (aturan dipasang di patch 3.4). Audit hanya aktifkan dan nonaktifkan, seperti D51.
- **D63 Produk.** Kode produk (SKU) wajib, huruf besar, unik per tenant; barcode opsional dan unik per tenant bila diisi; satuan
  wajib, kategori opsional; deskripsi opsional. Kode produk boleh diubah selama belum ada transaksi (aturan penguncian di
  Phase 4, daftar uji akhir no. 14). Foto, impor CSV, dan pajak produk ditunda.
- **D64 Angka.** Harga `numeric(14,2)` dan semua jumlah `numeric(14,3)`, jadi 2,5 kg bisa dicatat; ledger Phase 4 memakai
  skala yang sama. Stok minimum wajib, default 0. Database menolak angka negatif (`products_amounts_not_negative`).
- **D65 Pilihan kategori dan satuan** (menyambung D62). Produk baru hanya boleh memakai kategori dan satuan aktif milik tenant
  sendiri (422). Produk yang sudah memilikinya tetap boleh disimpan dengan pilihan itu walau sudah dinonaktifkan; berpindah ke
  yang nonaktif ditolak. Halaman ubah menawarkan yang aktif ditambah pilihan produk itu sendiri. Kunci ke kategori dan satuan
  adalah FK gabungan `(tenant_id, x_id)`.
- **D66 Batas paket produk.** Sama seperti outlet (D47): produk aktif dihitung, tambah dan aktifkan ulang diperiksa di bawah
  `lock_tenant`, tenant yang turun paket menyimpan datanya tetapi tidak bisa menambah atau mengaktifkan.
- **D67 Riwayat harga.** `product_price_changes` hanya bisa ditambah (`secure_append_only`: `empatra_app` hanya `SELECT` dan
  `INSERT`, dibuktikan test). Satu baris saat produk dibuat (harga lama kosong) dan satu baris tiap harga beli atau jual
  berubah, di transaksi yang sama dengan perubahan; mengubah nama atau data lain tidak menambah baris. Halaman ubah menampilkan
  20 baris terakhir dengan nama pengubahnya (nama dibaca di luar scope dengan filter tenant eksplisit, karena `users` tidak ber-RLS).
- **D68 Audit harga.** Selain riwayat, perubahan harga menulis `product.price_changed` dengan harga lama dan baru berskala 2
  desimal (`with_scale(2)`), dan aktifkan atau nonaktifkan menulis `product.activated` atau `product.deactivated`.
  Membuat dan mengubah data lain tidak diaudit.
- **D69 Daftar produk.** 25 baris per halaman, pencarian nama, kode, atau barcode (`contains`), filter status. Filter per
  kategori ditunda.
- **D70 Kode otomatis.** `MBR-000001` dan `SUP-000001` dari tabel `tenant_counters` (satu baris per tenant dan jenis, ber-RLS,
  `INSERT ... ON CONFLICT DO UPDATE ... RETURNING`), dinaikkan di bawah `lock_tenant`. Nomor yang kodenya sudah diketik admin
  dilewati. Admin boleh mengisi kode sendiri saat membuat (huruf besar, unik per tenant) dan mengubahnya; kode kosong pada ubah
  berarti tidak berubah. Tabel ini dipakai lagi untuk nomor dokumen di Phase 4.
- **D71 Supplier.** Hanya nama yang wajib; kontak person, telepon, email, alamat, catatan opsional. Informasi rekening ditunda
  ke Phase 4 (perlu desain perlindungan data). Tanpa batas jumlah (`plans` tidak punya kolomnya).
- **D72 Member.** Nama dan telepon wajib; email, alamat, catatan opsional; tanggal bergabung wajib (formulir mengisi hari ini
  menurut Asia/Jakarta). Telepon tidak unik. Riwayat pembelian, total belanja, dan transaksi terakhir ditunda sampai ada
  transaksi (daftar uji akhir no. 17). Tanpa batas jumlah.
- **D73 Fitur Member mengikuti paket.** `require_feature(Feature::Members)` (`middleware/feature_gate.rs`) membaca
  `has_members` dari snapshot langganan terbaru (`Subscription::latest_for`); tanpa fitur itu semua rute Member menjawab 403
  "Fitur Member tidak tersedia di paket Anda. Perpanjang atau pilih paket yang menyertakannya." Datanya tetap utuh. Supplier
  tersedia di semua paket. Halaman galat belum punya tautan ke Tagihan; menu **Tagihan** tetap terlihat.
- **D74 Menu mengikuti paket.** Prop bersama `features.members` dibuat di `HandleInertiaRequests::share`. Jebakan: `share`
  berjalan SEBELUM `resolve_tenant`, jadi `current_tenant_id()` kosong di sana; tenant diambil dari `request.user()` (sumber yang
  sama dengan `resolve_tenant`). Test pertama menangkap menu Member yang tidak pernah tampil.
- **D75 Audit.** Hanya aktifkan dan nonaktifkan supplier dan member (`supplier.activated` dan seterusnya), seperti D51.
- **D76 Kolom dan indeks `users`.** `users.deactivated_at` (kosong untuk semua user lama, jadi mereka tetap bisa masuk) dan indeks
  unik `(tenant_id, id)` sebagai sasaran FK gabungan dari tabel tenant. Super Admin tidak punya tenant; nilai kosong tidak
  bentrok di indeks unik. Migrasi diuji pada database berisi dan database kosong.
- **D77 User nonaktif.** Login memakai `validate` lalu `login` (bukan `attempt`): sandi diperiksa dulu, baru status, sehingga
  pesan "Akun ini dinonaktifkan. Hubungi admin usaha Anda." tidak membocorkan keberadaan email. `resolve_tenant` mengeluarkan
  sesi yang sedang berjalan dan mengalihkan ke login dengan pesan yang sama (user sudah dimuat, tanpa query tambahan). Admin
  hanya mengelola kasir tenantnya; admin lain, Super Admin, dan user tenant lain adalah 404, jadi admin tidak bisa
  menonaktifkan dirinya sendiri. Pesan login salah kini "Email atau password salah." (Indonesia).
- **D78 Atur ulang sandi.** Admin mengisi sandi baru di halaman terpisah (minimal 8, maksimal 72 karakter, label "kata sandi
  baru"). Hash baru mengubah sidik jari sesi, jadi semua sesi dan cookie "ingat saya" kasir itu berakhir di request berikutnya
  (terbukti test). Mengaktifkan kembali tidak mengubah sandi. Kasir belum bisa mengganti sandinya sendiri (daftar uji akhir no. 19).
- **D79 Penugasan.** `user_outlets` (tabel tenant, `secure`): FK gabungan `(tenant_id, user_id)` ke `users` dan
  `(tenant_id, outlet_id)` ke `outlets`, pasangan unik. Diatur lewat kotak centang di formulir tambah dan ubah, dalam satu
  transaksi; hanya outlet aktif milik tenant yang boleh dipilih (422 bila tidak, seluruh permintaan dibatalkan).
- **D80 Outlet nonaktif.** Penugasan tetap tersimpan dan tidak dihapus; formulir hanya mengubah penugasan ke outlet aktif.
  Panel `/kasir` hanya menampilkan irisan penugasan dan outlet aktif; mengaktifkan outlet kembali memulihkan akses. Pesan
  kosong dibedakan: "Belum ditugaskan ke outlet" dan "Semua outlet Anda sedang tidak aktif". Menonaktifkan outlet tidak ditolak
  karena ada penugasan (sejalan D62). Admin yang membuka `/kasir` melihat semua outlet aktif (asumsi dari blueprint 3.4: admin
  juga boleh berjualan).
- **D81 Batas `max_users`.** Yang dihitung: admin dan kasir tenant yang `deactivated_at`-nya kosong (Super Admin tidak). Urutan
  kunci: `lock_tenant`, `PlanLimits::of`, hitung, `ensure_room(Limited::Users)`, tulis `users` di luar `within_tenant`, lalu
  `within_tenant { penugasan, audit }` dalam transaksi yang sama. Aktifkan kembali diperiksa seperti tambah (D47).
- **D82 Email dan sandi awal.** Email disimpan huruf kecil, unik se-platform ("Email sudah dipakai.", D53). Pemeriksaan di aksi;
  indeks unik `users.email` menjaga balapan antar tenant. Sandi awal diisi admin, minimal 8 karakter.
- **D83 Audit.** `user.created`, `user.activated`, `user.deactivated`, `user.password_reset`, `user.outlets_assigned` (kode
  outlet yang ditambah dan dicabut). Sandi tidak pernah masuk entri. Mengubah nama atau email saja tidak diaudit. Ini
  menyimpang dari D51 karena user menyangkut keamanan.
- **D84 Antarmuka.** Menu "Akun kasir" (`/admin/cashiers`; menu "Kasir" sudah dipakai panel penjualan), daftar 25 baris dengan
  pencarian nama atau email dan filter status. Halaman Login menampilkan `FlashError`.
- **D54 Job tenant.** Pemblokiran job untuk tenant ditangguhkan ditunda ke Phase 4 (daftar uji akhir no. 12).

## 2a. Ringkasan Phase 3

- **Tabel tenant (sepuluh):** `outlets`, `warehouses`, `categories`, `units`, `products`, `product_price_changes` (tambah-saja),
  `tenant_counters`, `suppliers`, `members`, `user_outlets`. Semuanya lewat `tenant_table::secure` atau `secure_append_only`
  (RLS dipaksa, kebijakan `tenant_isolation`, indeks unik `(tenant_id, id)`, hak `empatra_app`); anak memakai kunci asing gabungan
  (enam pasangan, lihat A17 di runbook). `users` tetap tanpa RLS dan diberi kolom `deactivated_at`.
- **Batas paket yang ditegakkan:** `max_outlets`, `max_products`, `max_users` (admin dan kasir aktif), dan fitur Member (`has_members`),
  semuanya dari snapshot langganan terbaru di bawah `lock_tenant`. `has_export` menunggu Phase 5.
- **Pola yang dipakai ulang di Phase 4:** `db::transaction { lock_tenant; PlanLimits; within_tenant { ... } }`, keunikan di aksi dengan
  indeks unik sebagai penjaga, `Params<u64>` lalu `find` di dalam scope (milik tenant lain 404), kode otomatis lewat `tenant_counters`,
  audit hanya untuk perubahan status dan keamanan, daftar berhalaman 25 baris.
- **Uji:** 287 test lulus di sandbox dan di Windows pemilik. Skrip staging untuk role runtime sungguhan dijalankan di PostgreSQL 17
  sandbox pada patch 3.7 (hasil di bagian 2b), belum di staging pemilik.

## 2b. Temuan patch 3.7

Skrip B10 sampai B21 dan A15 sampai A17 dijalankan di sandbox sebagai `empatra_runtime` dan `empatra_owner` yang sungguhan (skema
dimuat dari migrasi patch 3.6 lewat `pg_dump`, bukan lewat `laravel migrate` sebagai pemilik). Hasil: semua nilai harapan terpenuhi:
RLS menyekat dua tenant uji pada sepuluh tabel, lupa `within_tenant` menghasilkan nol baris dan penulisan ditolak, penugasan lintas
tenant ditolak kunci gabungan, `users` tidak terbaca role tenant. Satu hal yang perlu diputuskan: **`empatra_runtime` memegang
`UPDATE` dan `DELETE` pada `product_price_changes`** (default privileges memberi hak penuh pada semua tabel pemilik). Tambah-saja
hanya dijaga untuk `empatra_app`, dan di luar scope role runtime tidak melihat baris, jadi tidak ada jalur di kode yang mengubah
riwayat; tetapi pengaman itu bergantung pada RLS, bukan hak tabel. Dicatat sebagai no. 23 di daftar uji akhir dan diputuskan sekali
untuk riwayat harga dan `stock_movements` di Phase 4.

Usulan antarmuka yang **belum dikerjakan** dan menunggu keputusan di `docs/phase-4-proposal.md` (keputusan 14): pengelompokan menu
admin menjadi Master, Transaksi, dan Sistem (sekarang datar dengan 8 butir), dan tautan "Lihat paket" ke Tagihan pada halaman 403 fitur paket
("Fitur Member tidak tersedia di paket Anda…").

## 3. Cara memverifikasi di Windows

```powershell
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --no-fail-fast
npm ci; npm run check:fix; npm run types:check; npm run check
laravel migrate        # database berisi: hanya migrasi baru patch ini (3.6: dua)
```

## 4. Belum terbukti

- Dua permintaan serentak (klik ganda): kunci `lock_tenant` hanya terbukti lewat alur satu koneksi (daftar uji akhir no. 10).
- Halaman Outlet dengan role `empatra_runtime` sungguhan; test memakai `SET LOCAL ROLE empatra_app` di dalam transaksi
  (daftar uji akhir no. 11).
- Tampilan di browser untuk Produk: diuji pemilik bersama patch 3.4 (konfirmasi pemilik di awal sesi patch 3.6).
- Pencarian `contains` pada puluhan ribu produk belum diukur (daftar uji akhir no. 15).
- Test yang memakai header `x-inertia` pada GET gagal (409) bila aset sudah di-build, karena pemeriksaan versi aset Inertia:
  pakai GET biasa, header itu hanya untuk POST, PUT, dan DELETE. Jalankan `npm run build` sebelum `cargo test` supaya sandbox
  dan Windows berperilaku sama (ditemukan di patch 3.5).
- Tampilan Supplier dan Member di browser: diuji pemilik bersama patch 3.5. Dua permintaan serentak yang meminta kode otomatis
  belum diuji dengan dua koneksi (no. 16).
- Gudang yang sudah berisi stok tidak boleh dinonaktifkan sembarangan: aturannya baru bisa dibuat di Phase 4
  (daftar uji akhir no. 13). Penonaktifan serentak dengan pemilihan gudang default dijaga `lock_tenant` (no. 10).
- Patch 3.6: tujuh butir uji browser (tambah kasir, `/kasir`, outlet dinonaktifkan, kasir dinonaktifkan, ganti kata sandi, email dan
  batas user, 404 lintas tenant) lulus pada 18 Desember 2026, diuji pemilik. Klik ganda pada slot user terakhir dan dua email kembar
  serentak antar tenant belum diuji dengan dua koneksi (no. 21). Halaman dengan role `empatra_runtime` sungguhan belum diuji lewat
  aplikasi (no. 20; skrip SQL-nya sudah jalan di sandbox). Kasir belum bisa mengganti sandinya sendiri (no. 19).
- Patch 3.7: skrip staging baru dijalankan di sandbox, belum di staging pemilik; bagian E runbook (alur aplikasi Phase 3) belum
  dijalankan oleh siapa pun. Hak penuh `empatra_runtime` pada tabel tambah-saja (no. 23).
