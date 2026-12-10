# Laporan Phase 2 — SaaS Management

Status: **sedang berjalan** (dimulai 9 Desember 2026). Aturan kerja antar-sesi ada di `docs/phase-0-report.md`
bagian 7. Titik mulai dan daftar patch ada di `docs/phase-1-report.md` bagian 5. Kalau ada konflik, bagian
"Keputusan" di sini mengalahkan blueprint v1.

## 1. Patch yang sudah dibuat

| # | Isi | Berkas utama |
|---|---|---|
| 1 | Tabel `plans` dan manajemen paket oleh Super Admin (daftar, tambah, ubah, arsip) | migrasi `create_plans_table`; `src/models/plan.rs`; `src/http/handlers/plans.rs`; `pages/platform/plans/`; `tests/plans.rs` |
| 2 | Tabel `subscriptions` dengan snapshot paket, trial saat tenant dibuat, kolom langganan di daftar tenant; harga paket menjadi `Decimal` | migrasi `create_subscriptions_table`; `src/models/subscription.rs`; `src/actions/start_trial.rs`; `src/http/handlers/tenants.rs`; `tests/subscriptions.rs`, `tests/tenant_creation.rs` |
| 3 | Middleware subscription: tenant `suspended` diblokir total, langganan berakhir menghentikan kasir setelah masa tenggang; banner langganan di panel admin | `src/http/middleware/subscription_check.rs`; `TenantAccess` di `src/models/subscription.rs`; `pages/tenant/Blocked.tsx`; `tests/subscription_access.rs` |
| 4 | Pengaturan rekening platform dan invoice: nomor berurutan, snapshot, bulanan atau tahunan, pembatalan | migrasi `create_platform_settings_table`, `create_invoices_table`; `src/models/invoice.rs`, `platform_setting.rs`; `src/actions/issue_invoice.rs`; `handlers/invoices.rs`, `platform_settings.rs`; `tests/invoices.rs`, `platform_settings.rs` |
| 5 | Sisi tenant: halaman tagihan admin tenant dan unggah bukti transfer; spike `payment_proofs` dihapus | migrasi `create_platform_payments_table`; `src/models/platform_payment.rs`; `src/actions/submit_payment.rs`; `handlers/billing.rs`; `pages/admin/billing/`; `tests/billing.rs` |

Jumlah test setelah patch 5: 108 (99 setelah patch 4, dikurangi 4 test spike `payment_proofs`, ditambah 13 di
`billing.rs`). Test lama yang memakai `/kasir` memberi tenantnya subscription lewat `Subscription::factory()`.

Setelah patch 2, database lokal harus dibuat ulang karena migrasi `create_plans_table` diubah sebelum dirilis:
`laravel migrate:fresh --seed`.

## 2. Keputusan

- **D8 Harga memakai `Decimal`** (`price`, `numeric(14,2)`, per bulan), sesuai skill `validation-and-input`. Form
  menerima 0 sampai 2 angka desimal. Keputusan awal di patch 1 memakai `bigint`; patch 2 menggantinya.
- **D9 Fitur paket berupa kolom boolean** di `plans` (`has_members`, `has_export`, `has_accounting_reports`),
  menggantikan tabel `plan_features` di blueprint 6.2. Batas berupa kolom integer (`max_outlets`, `max_users`,
  `max_products`); `NULL` berarti tak terbatas. Batas gudang, kasir, dan penyimpanan file ditambah lewat migrasi
  ketika modulnya ada, karena batas baru bisa ditegakkan setelah ada yang dihitung.
- **D10 Paket tidak dihapus, hanya diarsipkan** (`is_active = false`), karena subscription akan merujuknya. Kode paket
  (`slug`) tidak bisa diubah setelah dibuat. Paket tidak aktif tidak bisa dipilih untuk subscription baru.
- **D11 Snapshot** (blueprint 5.4): subscription menyalin nama, harga, batas, dan fitur paket saat dibuat, sehingga
  mengubah paket hanya memengaruhi subscription yang dibuat sesudahnya (ada test).
- **D12 Isi paket awal** (usulan, bukan final; diubah lewat halaman `/platform/plans` tanpa migrasi). Seeder lokal
  memuat tiga paket:

  | Paket | Harga / bulan | Outlet | User | Produk | Fitur |
  |---|---|---|---|---|---|
  | Starter | Rp 99.000 | 1 | 2 | 500 | dasar |
  | Bisnis | Rp 249.000 | 3 | 10 | 5.000 | member, ekspor |
  | Pro | Rp 499.000 | 10 | 30 | tak terbatas | member, ekspor, laporan akuntansi |

  Harga per tenant dengan batas outlet, bukan per outlet seperti banyak kompetitor. Di production paket dibuat
  lewat UI, bukan seeder.

- **D13 `subscriptions` adalah tabel platform**: punya `tenant_id` tetapi tanpa RLS dan tanpa hak untuk
  `empatra_app`, seperti `tenants`. Tenant tidak boleh mengubah langganannya sendiri (blueprint 5.3). Middleware dan halaman
  tagihan tenant membacanya dari kode platform dengan filter `tenant_id` yang eksplisit, bukan dari `within_tenant`.
  Test akses silang tenant wajib ditulis bersama halaman tenant pertama yang membacanya.
- **D14 Riwayat subscription = baris `subscriptions` itu sendiri.** Satu baris adalah satu periode dengan snapshot-nya;
  perpanjangan membuat baris baru. Tabel `subscription_histories` dari blueprint 6.2 tidak dibuat; peralihan status dicatat
  di `audit_logs` (`subscription.*`). Satu tenant hanya boleh punya satu subscription terbuka (`trialing` atau
  `active`); indeks unik parsial di database yang memaksanya.
- **D15 Trial (keputusan terbuka 15):** Super Admin memilih saat membuat tenant. Kotak "Mulai masa trial" dicentang
  secara default, dengan paket (default paket tengah) dan lama 1 sampai 90 hari (default 14). Tenant tanpa trial tidak punya
  subscription sampai Super Admin memberinya (halaman manajemen tenant, patch 6). Tenant tidak pernah memperpanjang
  trial sendiri.
- **D16 Status subscription:** `trialing`, `active`, `expired`, `canceled`.
- **D17 Akses tenant** dihitung oleh `TenantAccess::of` dari status tenant dan subscription terakhir (bukan `canceled`),
  berdasarkan tanggal, bukan status, jadi akses berakhir tepat waktu walau job expiry (patch 5) belum jalan:
  `Active` (periode berjalan), `Grace` (7 hari setelah `ends_at`, akses penuh), `Lapsed` (tanpa subscription atau tenggang
  habis), `Suspended`. Masa tenggang 7 hari adalah konstanta `GRACE_DAYS` (usulan awal, belum angka final dari keputusan
  terbuka 14). Subscription `canceled` tidak mendapat tenggang.
- **D18 Pembatasan akses** lewat `check_subscription(Needs)` setelah `resolve_tenant`: `Needs::Billing` (`/admin`)
  meloloskan semua tenant kecuali `Suspended`, supaya admin tetap bisa masuk melihat tagihan; `Needs::Operations`
  (`/kasir`) hanya meloloskan `Active` dan `Grace`. Tenant `suspended` diblokir total, termasuk admin dan sesi yang
  sudah berjalan, kecuali keluar (`/logout`). Pemblokiran berupa error `TenantBlocked` (403 untuk ditangguhkan, 402 untuk
  langganan berakhir) yang dirender sebagai halaman `tenant/Blocked`, atau JSON untuk klien API. Rute operasional
  baru di Phase 3 dan seterusnya wajib masuk grup `Needs::Operations`.

- **D19 Invoice:** bulanan atau tahunan; invoice tahunan menagih 10 kali harga bulanan paket (konstanta
  `YEARLY_MONTHS_CHARGED`) untuk 12 bulan. Jatuh tempo 7 hari setelah terbit (konstanta `DUE_DAYS`, usulan awal).
  Status `unpaid`, `paid`, `expired`, `voided`; `draft` dan `partially_paid` dari blueprint 5.5 tidak dipakai karena
  invoice langsung terbit dan pembayaran dicatat utuh. Invoice tidak dihapus: hanya yang `unpaid` bisa dibatalkan, dan
  yang `paid` tidak bisa.
- **D20 Nomor invoice** `INV-2026-000123`, urut per tahun tanpa celah. Penghitung ada di tabel `invoice_counters`; nomor
  diambil dengan upsert yang mengunci baris tahun itu sampai transaksi selesai, jadi dua request tidak mendapat nomor
  sama dan invoice yang gagal melepas nomornya (ada test). Tahun baru mulai dari `000001`.
- **D21 Rekening tujuan transfer** disimpan di `platform_settings` (satu baris, dijaga indeks unik) dan diubah Super
  Admin di `/platform/settings`. Invoice menyalin rekening saat terbit. Invoice tidak bisa dibuat sebelum rekening
  diisi (422; halaman buat invoice juga memperingatkan). Audit mencatat nama kolom yang berubah, bukan nilainya.
- **D22 Revisi rencana `attachments`:** bukti transfer adalah data platform yang harus bisa dibaca Super Admin.
  Tabel tenant ber-RLS tidak terbaca dari scope platform (role runtime tanpa tenant aktif melihat nol baris), jadi
  bukti transfer akan disimpan di tabel platform `platform_payments` (patch 5) dengan berkas di
  `billing-proofs/{tenant_id}/...` pada disk privat. Tabel `attachments` generik dengan RLS ditunda sampai fitur
  tenant yang butuh lampiran (Phase 3 dan 4, misalnya bukti pengeluaran). Spike `payment_proofs` dihapus saat unggah
  bukti yang sebenarnya dibuat.
- **D23 Unggah bukti transfer** (`/admin/billing`, hanya admin tenant): satu baris `platform_payments` per kiriman dengan
  status `submitted`, `verified`, `rejected`. Berkas JPEG, PNG, atau PDF maksimal 2 MB (jenis dibaca dari isi berkas,
  bukan nama), keterangan opsional maksimal 500 karakter, disimpan di disk privat `billing-proofs/{tenant_id}/` dan
  hanya disajikan oleh handler yang memeriksa tenant. Mengunggah bukti tidak mengubah invoice maupun subscription;
  hanya verifikasi Super Admin (patch 6) yang melakukannya. Satu invoice hanya boleh punya satu kiriman berstatus
  `submitted` atau `verified` (indeks unik parsial); kiriman `rejected` boleh diganti dengan unggahan baru. Invoice
  tenant lain adalah 404, bukan 403. Halaman tagihan memakai `Needs::Billing`, jadi tenant yang langganannya habis tetap
  bisa membayar; tenant `suspended` tidak.
- **D24 Audit untuk aksi tenant atas tabel platform:** role runtime tidak punya pengaturan tenant di luar `within_tenant`,
  sehingga baris audit ber-`tenant_id` ditolak kebijakan insert di production. Untuk aksi seperti `payment.submitted`
  dipakai `AuditLog::record_for_platform` (baris platform, id tenant di `details`). Lokal dan test berjalan sebagai
  superuser sehingga tidak memperlihatkan masalah ini; test hanya menegaskan bentuk barisnya.

## 3. Catatan teknis

- `plans` adalah tabel platform: tanpa `tenant_id` dan tanpa RLS (lihat `docs/tenant-isolation.md`).
- Form paket memakai `useForm` dan mengirim angka dan boolean sungguhan (JSON), bukan teks, supaya checkbox yang tidak
  dicentang terbaca `false` dan kotak batas yang kosong terbaca `NULL` (tak terbatas).
- Pembaruan paket hanya mencatat audit `plan.updated` bila ada nilai yang berubah. Ringkasan audit menormalkan harga ke
  dua desimal; membandingkan teks `"99000"` dan `"99000.00"` pernah membuat update tanpa perubahan tetap tercatat.
- `actions::start_trial` dipanggil di dalam transaksi pembuatan tenant dan akan dipakai lagi untuk memberi trial ke
  tenant yang sudah ada.

## 4. Belum terbukti

1. Form React mengirim JSON (angka sungguhan), sedangkan test memakai form teks. Coba di browser: tambah dan ubah paket
   (harga `Decimal` dari angka JSON), lalu buat tenant dengan trial dan tanpa trial, dan periksa kolom Langganan di
   `/platform`.
2. Pemblokiran hanya berlaku untuk request HTTP. Job antrean milik tenant yang ditangguhkan atau berakhir belum
   dihentikan; putuskan bersama job nyata pertama (Phase 1 sisa pekerjaan nomor 1).
3. Belum ada UI untuk menangguhkan tenant (patch 7); uji manual lewat SQL.
4. Halaman Pengaturan, Invoice, dan Buat invoice belum diuji di browser (form JSON, pilihan tenant dan paket, batal).
5. Halaman tagihan tenant belum diuji di browser, terutama unggah berkas lewat Inertia (`multipart`) dan membuka bukti
   di tab baru.
6. Disk `local` (`storage/app/private`) harus berada di penyimpanan yang tahan restart dan ikut backup di production,
   atau diganti disk S3; putuskan di runbook production.
7. Pembacaan `subscriptions` oleh role `empatra_runtime` di production (tabel platform tanpa RLS) belum diuji dengan
   aplikasi; masuk uji asap staging bersama middleware subscription.

## 5. Patch berikutnya

6. Verifikasi oleh Super Admin: daftar pembayaran, buka bukti, setujui atau tolak dengan alasan (kolom `reviewed_by`,
   `reviewed_at`, `rejection_reason`; alasan tampil di halaman tagihan tenant). Menyetujui menandai invoice `paid` dan
   mengaktifkan atau memperpanjang subscription dalam satu transaksi. Juga job expiry untuk invoice dan subscription
   (job nyata pertama, sekaligus uji worker dengan `tenant_id`).
7. Dashboard Super Admin dan manajemen tenant (tangguhkan, beri trial, status langganan dari `TenantAccess`).
