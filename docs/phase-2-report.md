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
| 6 | Verifikasi Super Admin: setujui atau tolak bukti transfer; menyetujui melunasi invoice dan memperpanjang subscription | migrasi `add_terms_to_invoices_table`, `add_review_to_platform_payments_table`; `src/actions/review_payment.rs`; `handlers/payments.rs`; `pages/platform/payments/`; `tests/payment_review.rs` |
| 7 | Job expiry terjadwal: invoice lewat jatuh tempo dan subscription yang berakhir ditandai `expired` | `src/actions/expire_overdue.rs`; `src/jobs/expire_overdue.rs`; `src/console/`; `AuditLog::record_by_system`; `tests/expiry.rs` |
| 8 | Dashboard Super Admin (ringkasan dan status langganan yang benar) dan manajemen tenant: detail, tangguhkan, aktifkan kembali, beri trial; jadwal job disesuaikan ke WIB; catatan produksi | `handlers/tenants.rs`, `areas.rs`; `pages/platform/Dashboard.tsx`, `tenants/Show.tsx`; `TenantAccess` membawa nama paket; `tests/tenant_management.rs`; `docs/production-notes.md` |
| 9 | Tenant meminta invoice sendiri di `/admin/billing` (pilih paket aktif dan periode), membatalkan invoice miliknya yang belum dibayar; banner "hubungi Empatra" diganti tombol "Perpanjang atau pilih paket"; audit `issue_invoice` dan pembatalan menjadi aksi platform | `src/actions/request_invoice.rs`, `void_invoice.rs`; `handlers/invoice_requests.rs`; `pages/admin/billing/Request.tsx`; `components/SubscriptionNotice.tsx`; `tests/invoice_requests.rs` |
| 10 | Dashboard (MRR, subscription yang akan berakhir), halaman riwayat aktivitas platform, telepon dan email pemilik, jumlah user dan pembayaran di halaman tenant, tanggal mulai trial, tambah dan akhiri trial | `actions/extend_trial.rs`, `handlers/trials.rs`, `trial_extensions.rs`, `tenant_contacts.rs`, `activity.rs`; migrasi `owner_phone` dan kebijakan baca audit; `pages/platform/activity/Index.tsx`; `tests/trial_management.rs`, `tenant_contacts.rs`, `platform_overview.rs` |
| 10.1 | Integritas invoice dan bukti: invoice dikunci saat dikirim, disetujui, ditolak, dibatalkan, atau di-expire; bukti yang tersangkut pada invoice yang tidak lagi `unpaid` bisa ditolak lewat halaman yang jelas; galat trial menjadi pesan di formulir | `actions/lock.rs`, `submit_payment.rs`, `review_payment.rs`, `void_invoice.rs`, `expire_overdue.rs`; `pages/platform/payments/Show.tsx`; `tests/invoice_integrity.rs` |
| 11 | Pesan validasi dan halaman galat berbahasa Indonesia; galat 409 dan 422 dari formulir kembali ke halaman dengan alasannya; satu invoice belum dibayar per tenant untuk Super Admin juga; tugas contoh `inspire` dihapus | `handlers/*.rs` (atribut `#[validate]`), `app.rs`, `pages/Error.tsx`, `components/FlashError.tsx`, `actions/issue_invoice.rs`; `tests/messages_and_errors.rs` |
| 12 | Bahasa pengguna ("kode" menggantikan "slug", label pesan sama dengan label formulir, `noValidate`), runbook dan skrip SQL uji asap staging, usulan Phase 3 | `docs/staging-smoke-test.md`, `staging-checks-owner.sql`, `staging-checks-runtime.sql`, `phase-3-proposal.md` |

Jumlah test setelah patch 11: 197 (189 ditambah 8 di `messages_and_errors.rs`). Setelah patch 10.1: 189 (184 ditambah 5 di `invoice_integrity.rs`). Setelah patch 10: 184 (157 ditambah 27: 11 di `trial_management.rs`, 5 di `tenant_contacts.rs`, 11 di `platform_overview.rs`). Setelah patch 9: 157 (138 ditambah 19 di `invoice_requests.rs`). Setelah patch 8: 138 (129 setelah patch 7, ditambah 9 di `tenant_management.rs`). Setelah patch 7: 129 (121 setelah patch 6, ditambah 8 di `expiry.rs`). Setelah patch 6: 121 (108 setelah patch 5, ditambah 13 di `payment_review.rs`). Test lama yang memakai
`/kasir` memberi tenantnya subscription lewat `Subscription::factory()`.

Patch 2 mengubah migrasi `create_plans_table` sebelum dirilis, sehingga database lokal yang lebih lama harus dibuat ulang
dengan `laravel migrate:fresh --seed`. Patch 6 hanya menambah migrasi baru dan mengisi invoice lama (backfill).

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
  subscription sampai Super Admin memberinya (halaman manajemen tenant, patch 8). Tenant tidak pernah memperpanjang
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
- **D25 Perpanjangan saat pembayaran disetujui** (`approve_payment`, satu transaksi): periode baru berstatus `active`
  dan mulai saat persetujuan; invoice menjadi `paid`, bukti `verified` dengan `reviewed_by` dan `reviewed_at`. Subscription
  terbuka yang masih berjalan ditutup saat itu juga (`expired`, `ends_at` dipotong ke sekarang) dan sisa waktunya
  ditambahkan ke periode baru bila statusnya `active`, jadi membayar lebih awal tidak menghilangkan hari. Trial ditutup tanpa
  membawa sisa harinya. Subscription yang sudah lewat `ends_at` hanya ditandai `expired` dengan tanggal akhirnya tetap.
  Panjang periode memakai bulan kalender (1 atau 12, dihitung dalam UTC). Penolakan wajib beralasan (maksimal 500
  karakter), invoice tetap `unpaid`, dan alasan tampil di halaman tagihan tenant.
- **D26 Invoice menyimpan syarat paketnya**: selain nama dan nominal, invoice menyalin harga bulanan, batas, dan fitur paket
  saat terbit, dan subscription baru dibangun dari invoice, bukan dari paket yang mungkin sudah diubah (ada test).
  Migrasi mengisi invoice lama dari paketnya (invoice tahunan: nominal dibagi 10).
- **D27 Invoice yang bukti pembayarannya sedang menunggu** tidak bisa dibatalkan (409); tolak bukti dulu.
- **D28 Job expiry** (`ExpireOverdue`, antrean `database`): dijadwalkan harian pukul 02:00 (zona waktu aplikasi) lewat
  `schedule.job`, dan bisa dikirim manual dengan `laravel billing:expire` (memakai worker yang sama). Hanya merapikan
  status: invoice `unpaid` yang lewat `due_at` menjadi `expired`, subscription `trialing` atau `active` yang lewat `ends_at`
  menjadi `expired`. Invoice yang bukti pembayarannya masih menunggu verifikasi tidak di-expire. Akses tenant tetap
  dihitung dari tanggal oleh `TenantAccess`, jadi telatnya job tidak memberi atau mencabut akses (ada test). Job aman
  diulang (idempoten). Setiap perubahan dicatat sebagai entri audit sistem (`AuditLog::record_by_system`: tanpa
  `actor_id` dan `tenant_id`; id tenant di `details`).
- **D29 Penjadwalan dalam UTC:** penjadwal membaca waktu dalam UTC, sehingga `daily_at("02:00")` berjalan pukul 09:00 WIB.
  Job expiry dipindah ke `19:00` UTC (02:00 WIB). Lihat `docs/production-notes.md` bagian 1.
- **D30 Penangguhan tenant:** Super Admin menangguhkan dengan alasan wajib (maksimal 500 karakter) yang hanya tersimpan di
  audit (`tenant.suspended`); tenant melihat pesan umum. Hanya tenant `active` yang bisa ditangguhkan dan hanya tenant
  `suspended` yang bisa diaktifkan (409 untuk sebaliknya). Aktifkan kembali mengembalikan akses sesuai langganannya.
- **D31 Beri trial manual** hanya untuk tenant yang tidak punya subscription terbuka (409 bila ada); tenant yang sudah
  berlangganan harus membayar periode baru. Paket harus aktif, lama 1 sampai 90 hari.
- **D32 Dashboard:** status langganan tiap tenant dihitung server dengan `TenantAccess` (aktif, trial, masa tenggang,
  berakhir, belum berlangganan, ditangguhkan) dan kartu ringkasan menghitung dari data itu; pembayaran yang menunggu dan
  invoice belum dibayar muncul sebagai tautan. `TenantAccess` kini membawa `plan_name`.
- **D36 Kontak pemilik:** kolom baru `tenants.owner_phone` (opsional, bentuk telepon sederhana: angka, spasi, tanda hubung, `+` di awal;
  6 sampai 20 karakter), diisi saat membuat tenant dan diubah di halaman tenant (`PUT /platform/tenants/{tenant}/contact`).
  Email pemilik tidak punya kolom: ia email admin tenant pertama (user `tenant_admin` dengan id terkecil), yang memang akun
  masuknya. Audit `tenant.contact_updated` hanya mencatat nama kolom yang berubah, bukan nomornya, dan tidak ditulis bila
  nomornya sama. Tenant lama mendapat telepon kosong.
- **D37 Kendali trial:** tanggal mulai boleh hari ini atau mundur sampai 30 hari (kolom formulir tanggal; server menerima
  `started_days_ago` 0 sampai 30, supaya zona waktu browser tidak ikut menentukan). Trial yang akhirnya sudah lewat ditolak
  (422). Menambah masa trial 1 sampai 90 hari: dihitung dari akhir trial, atau dari sekarang bila akhir trial sudah lewat tetapi
  job malam belum menandainya, jadi tambahan selalu berarti `days` hari nyata. Mengakhiri trial menjadikannya `canceled` dengan
  `ends_at` sekarang, tanpa masa tenggang (D17); admin tenant tetap bisa masuk untuk membayar. Keduanya hanya untuk
  trial yang sedang berjalan (409 selain itu) dan masing-masing tercatat di audit (`subscription.trial_extended`,
  `subscription.trial_ended`). Tidak ada batas total lama trial; tiap perpanjangan dibatasi 90 hari.
- **D38 Dashboard:** "akan berakhir" memuat subscription `trialing` dan `active` yang berakhir dalam 7 hari (sama dengan
  masa tenggang), diurutkan yang paling dekat. MRR adalah jumlah harga bulanan snapshot subscription `active` yang masih
  berjalan, tanpa trial. Subscription tahunan dihitung dengan harga bulanan penuh padahal tenant membayar 10 bulan untuk 12,
  jadi angkanya sedikit lebih tinggi dari pendapatan tunai; labelnya "harga paket".
- **D41 Satu invoice belum dibayar per tenant, siapa pun penerbitnya:** `actions::issue_invoice` mengunci baris tenant lalu memeriksa
  invoice `unpaid` di bawah kunci itu. Kalau ada, hasilnya 409 dengan nomor invoice-nya (Super Admin) atau pengalihan ke invoice
  itu (tenant, lewat `request_invoice`). Klik ganda tidak bisa menerbitkan dua invoice. Tidak ada indeks unik di database: data
  lama boleh punya lebih dari satu invoice `unpaid`, dan semua jalur penulisan lewat `issue_invoice`.
- **D42 Pesan validasi:** crate 0.2.0 tidak punya berkas bahasa atau pengaturan locale; pesan bawaannya Inggris dan hanya bisa diganti
  per kolom (`label`), per aturan (`.message("...")`), dan per tipe (`invalid`). Makro `#[validate]` hanya menerima teks literal,
  jadi kalimat Indonesia ditulis langsung di setiap atribut (`:Attribute` dan `:max` tetap dipakai) dan tiap kolom diberi `label`
  Indonesia. Kolom atau aturan baru harus mengikuti pola yang sama; test `messages_and_errors.rs` memeriksa sebagian pesannya.
  Aturan yang tidak dipakai aplikasi (misalnya `in`, `url`) tetap berbahasa Inggris sampai ada yang memakainya.
- **D43 Galat bagi pengguna:** halaman galat Inertia (`pages/Error.tsx`) berbahasa Indonesia untuk 401, 402, 403, 404, 409, 419, 422, 429, 500,
  dan 503, dengan tombol Kembali dan Ke beranda. Pesan bawaan framework hanya berupa frasa Inggris ("Conflict"), jadi bila pesannya
  hanya frasa itu, halaman memakai kalimat Indonesianya sendiri. Formulir yang ditolak dengan 409 atau 422 (permintaan Inertia
  selain GET) dialihkan kembali (303) dengan alasan di spanduk merah (`flashError`), memakai pesan dari galat domain
  (`#[error("...")]`); status tanpa pesan sendiri mendapat kalimat umum. Tanpa header Inertia (API, uji) statusnya tetap.
- **D44 Bahasa pengguna:** kata teknis tidak dipakai di layar. Yang tampil sebagai "slug" di kode kini selalu "kode" (kode paket,
  kode tenant), dan label di pesan validasi sama dengan label di formulir ("Nama usaha", "Password admin", "Atas nama", "Berkas bukti"),
  supaya pesan galat menyebut kolom yang sama dengan yang dilihat pengguna. Nama kolom, rute, dan kode tetap `slug`. Formulir yang
  memuat kolom email memakai `noValidate`, sehingga pesan validasi yang tampil adalah pesan Indonesia dari server, bukan pesan
  Inggris bawaan browser. Kolom baru harus mengikuti aturan ini: label di `#[validate]` diambil dari label di formulir.
- **D40 Integritas invoice dan bukti:** setiap aksi yang mengubah invoice atau menilai bukti untuk invoice itu (`submit_payment`,
  `approve_payment`, `reject_payment`, `void_invoice`, `expire_overdue`) mengunci baris invoice (`actions::lock::lock_invoice`),
  lalu membaca ulang invoice dan buktinya sebelum memutuskan. Dua aksi yang bersamaan jadi bergantian: bukti tidak bisa masuk ke
  invoice yang sedang dibatalkan, dan satu bukti tidak bisa disetujui dan ditolak sekaligus. Keadaan "bukti menunggu pada
  invoice yang bukan `unpaid`" tidak bisa lagi terbentuk lewat aplikasi, tetapi bisa ada di data dari versi lama (invoice
  dibatalkan sebelum aturan D27 ada). Bukti seperti itu tidak bisa disetujui (D25, 409), hanya ditolak; halaman bukti
  menyembunyikan tombol setujui, menjelaskan alasannya, dan mengisi alasan penolakan standar. Menyetujui bukti pada invoice
  yang sudah dibatalkan sengaja tidak didukung: uang yang sudah masuk diurus lewat invoice baru.
- **D39 Riwayat aktivitas** (`/platform/activity`, hanya baca, 50 baris per halaman, filter awalan aksi dan tenant): hanya entri
  platform (`tenant_id` kosong). Filter tenant mencocokkan `details.tenant_id` atau subjek tenant itu sendiri. Kebijakan
  `audit_logs_select` tidak pernah meloloskan baris tanpa tenant, jadi di production role runtime akan melihat nol baris.
  Migrasi baru menambah kebijakan `audit_logs_platform_select`: baris platform terbaca hanya selama `app.scope = 'platform'`,
  yang diatur `AuditLog::within_platform_scope` untuk satu transaksi. Query yang lupa scope tetap tidak membaca apa-apa, dan
  scope ini tidak membuka baris tenant. Tautan halaman dibuat di sisi frontend karena tautan paginator membuang filter.
- **D33 Tenant meminta invoice** (`/admin/billing/invoices/create`, hanya admin tenant): boleh memilih paket aktif mana pun,
  bulanan atau tahunan (tahunan menagih `YEARLY_MONTHS_CHARGED` bulan; halaman menampilkan nominal dari server lewat
  `actions::amount_for`). Tenant selalu dari user yang login, bukan dari form (D3). Satu tenant hanya punya satu invoice
  `unpaid`: `actions::request_invoice` mengunci baris tenant (`select ... for update`) di dalam transaksi, lalu bila sudah ada
  invoice belum dibayar, tenant diarahkan ke invoice itu, bukan membuat yang kedua. Sejak patch 11 aturan ini berlaku untuk semua penerbit (D41), tanpa indeks unik di database. Tenant yang langganannya sudah
  berakhir tetap boleh meminta (`Needs::Billing`); tenant `suspended` tidak (D18). Kalau rekening platform belum diisi,
  tenant melihat "Pembayaran belum bisa diproses. Hubungi Empatra." dan tidak ada invoice yang terbit.
- **D34 Tenant membatalkan invoice** (`DELETE /admin/billing/{invoice}`): hanya invoice `unpaid` miliknya yang tidak punya bukti
  berstatus `submitted` (aturan D27, kini satu fungsi `actions::void_invoice` untuk Super Admin dan tenant; baris invoice
  dikunci selama pemeriksaan). Bukti yang ditolak tidak menghalangi. Invoice yang lewat jatuh tempo tetapi belum di-expire job
  tetap bisa dibatalkan. Invoice tenant lain adalah 404, tanpa perubahan dan tanpa audit.
- **D35 Audit `invoice.issued` dan `invoice.voided` selalu aksi platform** (`record_for_platform`, `tenant_id` baris audit
  kosong, id tenant di `details`), karena `AuditLog::record` mengambil `tenant_id` dari context dan akan ditolak kebijakan insert
  jika dipanggil oleh admin tenant di production (D24). `details` membawa `requested_by_tenant` atau `voided_by_tenant`. Untuk
  Super Admin hasilnya sama dengan sebelumnya.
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
- Produksi butuh dua proses berjalan: worker (`queue:work`) dan satu entri cron per menit yang menjalankan
  `schedule:run`. Tanpa keduanya tidak ada yang di-expire, tetapi akses tenant tetap benar karena dihitung dari tanggal.

## 4. Belum terbukti

Terbukti di browser: form paket, tenant (dengan dan tanpa trial), pengaturan, invoice, tagihan dan unggah bukti tenant,
serta halaman Pembayaran Super Admin (periksa, tolak, setujui).

1. Pemblokiran tenant hanya berlaku untuk request HTTP. Job antrean milik tenant yang ditangguhkan atau berakhir belum
   dihentikan; putuskan bersama job tenant pertama (Phase 3).
2. Halaman detail tenant (tangguhkan, aktifkan, beri trial) dan ringkasan di dashboard belum diuji di browser.
3. Jam penjadwalan (`schedule:run` pada pukul 02:00) belum diamati; job, perintah, dan worker database sungguhan sudah
   diuji (lihat D28).
4. ~~Pesan validasi berbahasa Inggris~~ Ditangani di patch 11 (D42); aturan yang belum dipakai aplikasi tetap Inggris.
5. Penyimpanan bukti, cron, dan worker di production: lihat `docs/production-notes.md`.
6. ~~Pembacaan tabel platform oleh `empatra_runtime`~~ Terbukti di staging tiruan 15 Desember 2026 (B9 dan alur C berjalan sebagai role
   runtime; lihat `docs/staging-results-2026-12-15.md`). Yang belum: server Linux sungguhan, masuk `docs/final-test-checklist.md` butir 1.
7. ~~Patch 9: halaman permintaan invoice dan audit tenant~~ Diuji di browser oleh pemilik (13 Desember) dan penerimaan audit
   `invoice.issued` oleh kebijakan insert dengan role `empatra_runtime` terbukti di staging tiruan. Kunci baris tenant dengan dua
   koneksi bersamaan masih belum terbukti (checklist butir 2).
8. ~~Patch 10: halaman aktivitas, dashboard, formulir trial~~ Diuji di browser oleh pemilik (14 Desember); kebijakan
   `audit_logs_platform_select` terbukti dengan role `empatra_app` di test dan dengan `empatra_runtime` di staging tiruan (B3, B6, B8).
   Yang tersisa: tanggal mulai trial di zona waktu lain (checklist butir 3) dan volume data besar (butir 4).
9. ~~Celah `submit_payment` tanpa kunci~~ Ditutup di patch 10.1 (D40). Kunci baris belum diuji dengan dua koneksi bersamaan:
   test hanya membuktikan urutan aksi dan keadaan akhir, bukan balapan sebenarnya (checklist butir 2).
10. Uji asap staging selesai (staging tiruan, 15 Desember 2026): kriteria yang menahan Phase 3 terpenuhi. Phase 2 selesai.
    Uji menyeluruh ditunda ke akhir proyek oleh keputusan pemilik: `docs/final-test-checklist.md`.

## 5. Pemeriksaan akhir terhadap blueprint (12 Desember 2026)

Daftar periksa Phase 2 (blueprint bagian 13) sudah terpenuhi untuk intinya, dan keluaran fase ("tenant dapat memiliki dan
memperpanjang subscription") tercapai lewat invoice yang dibuat Super Admin. Pemeriksaan butir demi butir terhadap bagian 5
menemukan celah berikut.

| Butir blueprint | Status | Catatan |
|---|---|---|
| 5.1 Total, aktif, trial, expired, suspended; invoice belum dibayar; pembayaran menunggu | Selesai | Dashboard `/platform`. |
| 5.1 Subscription yang akan berakhir | Selesai (patch 10) | D38. |
| 5.1 Pendapatan berulang (MRR) | Selesai (patch 10) | D38. |
| 5.1 Riwayat aktivitas platform | Selesai (patch 10) | D39. |
| 5.2 Nama, kode, tanggal registrasi, status, paket, status dan tanggal subscription | Selesai | Daftar dan halaman detail tenant. |
| 5.2 Email pemilik, nomor telepon | Selesai (patch 10) | D36. |
| 5.2 Jumlah outlet, user, gudang | Sebagian | Jumlah user tampil (patch 10); outlet dan gudang belum ada (Phase 3). |
| 5.2 Buat tenant, aktif atau tangguhkan, beri trial, riwayat subscription, lihat invoice | Selesai | |
| 5.2 Lihat pembayaran per tenant | Selesai (patch 10) | 20 bukti terbaru di halaman tenant. |
| 5.2 Ubah paket | Sebagian | Dilakukan lewat invoice paket lain yang disetujui; belum ada aksi langsung. |
| 5.2 Tambah masa trial, akhiri trial | Selesai (patch 10) | D37. |
| 5.3 Trial 14 hari, manual, tanpa perpanjangan sendiri, data tidak dihapus, pembatasan setelah tenggang | Selesai | D15, D17, D18. |
| 5.3 Tentukan tanggal mulai trial | Selesai (patch 10) | D37, sampai 30 hari ke belakang. |
| 5.3 Setelah trial, tenant diarahkan ke proses berlangganan | Selesai (patch 9) | Banner memuat tombol "Perpanjang atau pilih paket". |
| 5.4 Paket dapat dikonfigurasi, snapshot saat subscription dibuat | Selesai | Batas gudang, kasir, dan penyimpanan ditunda (D9). |
| 5.4 Batas paket (outlet, user, produk) | Ditunda | Tersimpan di subscription, tetapi belum ditegakkan karena belum ada outlet, user, dan produk yang dibuat tenant (Phase 3). |
| 5.5 Tenant memilih paket atau meminta perpanjangan | Selesai (patch 9) | D33, D34. |
| 5.5 Invoice (nomor, paket, periode, nominal, instruksi), unggah bukti, verifikasi, aktivasi, audit | Selesai | D19 sampai D27. |
| Definition of Done: keadaan error | Selesai (patch 11) | D42, D43. |

Yang sengaja tidak dikerjakan di Phase 2: status `draft` dan `partially_paid` (D19), `subscription_histories` (D14), dan
`attachments` generik (D22).

## 6. Patch berikutnya

9. ~~**Tenant meminta invoice sendiri**~~ Selesai (D33 sampai D35). Rencana awal: admin tenant memilih paket dan periode di halaman tagihan,
   sistem menerbitkan invoice dengan `issue_invoice`, dibatasi satu invoice belum dibayar per tenant, audit sebagai aksi
   platform (D24). Banner "hubungi Empatra" berganti dengan tombol "Perpanjang atau pilih paket".
10. ~~**Melengkapi dashboard dan manajemen tenant**~~ Selesai (D36 sampai D39).
11. ~~**Perapian**~~ Selesai (D41 sampai D43).
12. **Uji asap staging** dengan role database production (`docs/production-notes.md` bagian 6), lalu Phase 3.
