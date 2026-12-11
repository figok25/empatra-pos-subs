# Laporan Phase 1 — Foundation

Status: **selesai** (9 Desember 2026). Ringkasan untuk sesi berikutnya. Aturan kerja antar-sesi tetap
di `docs/phase-0-report.md` bagian 7. Kalau ada konflik, bagian "Keputusan" di sini mengalahkan blueprint v1.

## 1. Hasil

Output Phase 1 tercapai: Super Admin membuat tenant beserta admin pertamanya, dan tiap user login ke ruang
yang sesuai role-nya. Jumlah test yang diharapkan setelah patch pembersihan: 48 (50 sebelum pembersihan,
dikurangi 5 test probe dan Welcome, ditambah 3 test baru). Konfirmasi dengan `cargo test`.

| Fitur | Berkas utama |
|---|---|
| Tenant, role, relasi user | migrasi `create_tenants_table`, `add_role_and_tenant_to_users_table`; `src/models/tenant.rs`, `user.rs` |
| Akses per area | `AreaPolicy` di `src/models/user.rs`; `src/http/handlers/areas.rs`, `dashboard.rs` |
| Tenant resolver | `src/http/middleware/tenant_resolve.rs` (fungsi `resolve_tenant`) |
| Isolasi tenant | `within_tenant` di `src/models/tenant.rs`; migrasi `create_empatra_app_role`; `docs/tenant-isolation.md` |
| Layout | `resources/js/layouts/` (Admin, Cashier, Platform), halaman di `pages/admin`, `pages/cashier`, `pages/platform` |
| Audit log | migrasi `create_audit_logs_table`; `src/models/audit_log.rs` (`AuditLog::record`) |
| Pembuatan tenant | `src/http/handlers/tenants.rs`; `pages/platform/tenants/Create.tsx` |

Akun seed lokal (`laravel migrate:fresh --seed`, password `password`): `superadmin@empatra.test`,
`admin@demo.empatra.test`, `cashier@demo.empatra.test`.

## 2. Keputusan

- **D1 Satu tabel `users`** untuk Super Admin dan user tenant. Kolom `role` (`super_admin`, `tenant_admin`,
  `cashier`) dan `tenant_id`; constraint database memaksa Super Admin tanpa tenant dan role lain dengan tenant.
- **D2 Area dan URL:** `/platform` (Super Admin), `/admin` (Admin Tenant), `/kasir` (Kasir dan Admin Tenant,
  karena matriks 3.4 mengizinkan Admin menjual). `/dashboard` hanya mengarahkan sesuai role. Super Admin tidak
  masuk area tenant; akses dukungan lewat impersonation (3.1) belum dibuat.
- **D3 Tenant aktif** selalu berasal dari user yang login, disimpan di context dengan kunci `tenant_id` oleh
  `resolve_tenant`. Tidak pernah dari query string, header, atau form (ada test).
- **D4 Dua lapis isolasi:** filter di aplikasi dan RLS PostgreSQL. Kerja bisnis berjalan lewat
  `within_tenant(async || ...)`, termasuk di dalam job. Seluruh request tidak dibungkus satu transaksi,
  karena session, cache, dan queue ikut transaksi aktif. Detail: `docs/tenant-isolation.md`.
- **D5 `audit_logs` satu tabel** (menggantikan `platform_audit_logs`), `tenant_id` kosong berarti tindakan
  platform. Hanya bisa ditambah. Catat dengan `AuditLog::record` di transaksi yang sama dengan perubahannya.
- **D6 Admin pertama tenant** dibuat Super Admin dengan password awal; belum ada alur undangan atau reset.
- **D7 Role dan permission** baru berupa akses per area. Izin per modul menyusul bersama modulnya.

## 3. Jebakan teknis yang sudah ditemui

- `#[middleware]` membuat tipe bernama sama dengan fungsinya; jangan beri modul nama yang sama
  (modul `tenant_resolve`, fungsi `resolve_tenant`).
- `db::transaction` menerima closure `AsyncFnOnce`. Query di dalamnya ikut transaksi walau tidak lewat `tx`.
- Test client tidak mengikuti redirect kecuali diminta; pakai `assert_redirect_to`.
- Test berjalan di dalam satu transaksi: tabel probe dibuat di test dan hilang sendiri. `SET LOCAL ROLE` dan
  `set_config(.., true)` bertahan sampai transaksi test selesai, jadi `within_tenant` memanggil `RESET ROLE`.
- `FORCE ROW LEVEL SECURITY` juga membatasi pemilik tabel; superuser tetap lolos (dev lokal memakai `postgres`).
- Koneksi yang dipakai ulang melaporkan `app.tenant_id` kosong, bukan `NULL`; policy memakai `NULLIF`.
- Macro `db::query!`: tulis kurung kurawal literal sebagai `{{` dan `}}`; id `u64` diikat sebagai `i64`.
- Windows: hentikan worker sebelum `cargo build` atau `cargo test`.

## 4. Belum terbukti dan sisa pekerjaan

1. Uji worker sungguhan dengan kunci `tenant_id` dan `within_tenant` (test memakai koneksi sync). Job nyata pertama
   (Phase 2 patch 7, `ExpireOverdue`) adalah job platform tanpa tenant dan sudah diuji dengan worker database; uji dengan
   `tenant_id` menunggu job tenant pertama di Phase 3.
2. Tata letak role di `docs/database-production.md` baru diuji dengan skema tiruan, belum dengan aplikasi.
3. Tes kontensi row locking dengan dua koneksi (blueprint 11.3) dan penanganan uang dengan `Decimal`
   (blueprint melarang float): keduanya untuk Phase 3 dan 4.
4. ~~Tenant berstatus `suspended` belum menghalangi akses~~ Selesai di Phase 2 patch 3 (`docs/phase-2-report.md` D18).
5. ~~Spike `payment_proofs`~~ Diganti di Phase 2 patch 5 oleh unggah bukti transfer yang sebenarnya (`platform_payments`,
   `docs/phase-2-report.md` D23); `attachments` generik ditunda (D22). Test akses silang tenant wajib untuk setiap tabel bisnis baru.
6. Alur undangan dan reset password untuk admin tenant, impersonation Super Admin, dan rate limit pembuatan tenant.
7. Naikkan `actions/upload-artifact@v4` di workflow rilis (Node 20 usang); strip simbol biner rilis bila perlu.

## 5. Titik mulai Phase 2

Acuan: blueprint bagian 5 (5.1 sampai 5.5) dan checklist Phase 2 di bagian 12. Usulan patch kecil:

1. Tabel `plans` dan manajemen paket oleh Super Admin.
2. Tabel `subscriptions`, trial 14 hari saat tenant dibuat (keputusan terbuka nomor 15 di blueprint),
   dan status tenant.
3. Middleware subscription (blueprint 9.5 langkah 4): batasi akses sesuai status, termasuk tenant `suspended`.
4. ~~`attachments` menggantikan `payment_proofs`, lalu invoice dan unggah bukti~~ Direvisi: invoice (patch 4) dan unggah bukti ke `platform_payments` (patch 5), lihat `docs/phase-2-report.md` D22-D23.
5. Verifikasi manual oleh Super Admin, expiry, dan grace period.
6. Dashboard Super Admin dan manajemen tenant (daftar, detail, tangguhkan) di atas halaman `/platform`.

Setiap patch: migrasi, validasi, otorisasi, isolasi tenant, UI sesuai role, audit untuk tindakan sensitif,
test, dan dokumentasi (definisi selesai di blueprint 14).
