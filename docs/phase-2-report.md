# Laporan Phase 2 — SaaS Management

Status: **sedang berjalan** (dimulai 9 Desember 2026). Aturan kerja antar-sesi ada di `docs/phase-0-report.md`
bagian 7. Titik mulai dan daftar patch ada di `docs/phase-1-report.md` bagian 5. Kalau ada konflik, bagian
"Keputusan" di sini mengalahkan blueprint v1.

## 1. Patch yang sudah dibuat

| # | Isi | Berkas utama |
|---|---|---|
| 1 | Tabel `plans` dan manajemen paket oleh Super Admin (daftar, tambah, ubah, arsip) | migrasi `create_plans_table`; `src/models/plan.rs`; `src/http/handlers/plans.rs`; `pages/platform/plans/`; `tests/plans.rs` |

Jumlah test yang diharapkan setelah patch 1: 61 (48 sebelumnya ditambah 13 di `tests/plans.rs`). Konfirmasi dengan
`cargo test`.

## 2. Keputusan

- **D8 Harga dalam rupiah penuh** (`price`, `bigint`, per bulan), bukan `decimal`. Rupiah tidak memakai sen, jadi nilainya
  tepat dan bukan float. `Decimal` tetap dipakai untuk kuantitas pecahan dan uang transaksi di Phase 3 dan 4.
- **D9 Fitur paket berupa kolom boolean** di `plans` (`has_members`, `has_export`, `has_accounting_reports`),
  menggantikan tabel `plan_features` di blueprint 6.2. Batas berupa kolom integer (`max_outlets`, `max_users`,
  `max_products`); `NULL` berarti tak terbatas. Batas gudang, kasir, dan penyimpanan file ditambah lewat migrasi
  ketika modulnya ada, karena batas baru bisa ditegakkan setelah ada yang dihitung.
- **D10 Paket tidak dihapus, hanya diarsipkan** (`is_active = false`), karena subscription akan merujuknya. Kode paket
  (`slug`) tidak bisa diubah setelah dibuat. Paket tidak aktif tidak bisa dipilih untuk subscription baru.
- **D11 Snapshot** (blueprint 5.4): subscription menyalin harga, batas, dan fitur saat dibuat (patch 2), sehingga
  mengubah paket hanya memengaruhi subscription yang dibuat sesudahnya.
- **D12 Isi paket awal** (usulan, bukan final; diubah lewat halaman `/platform/plans` tanpa migrasi). Seeder lokal
  memuat tiga paket:

  | Paket | Harga / bulan | Outlet | User | Produk | Fitur |
  |---|---|---|---|---|---|
  | Starter | Rp 99.000 | 1 | 2 | 500 | dasar |
  | Bisnis | Rp 249.000 | 3 | 10 | 5.000 | member, ekspor |
  | Pro | Rp 499.000 | 10 | 30 | tak terbatas | member, ekspor, laporan akuntansi |

  Harga per tenant dengan batas outlet, bukan per outlet seperti banyak kompetitor. Di production paket dibuat
  lewat UI, bukan seeder.

## 3. Catatan teknis

- `plans` adalah tabel platform: tanpa `tenant_id` dan tanpa RLS (lihat `docs/tenant-isolation.md`).
- Form paket memakai `useForm` dan mengirim angka dan boolean sungguhan (JSON), bukan teks, supaya checkbox yang tidak
  dicentang terbaca `false` dan kotak batas yang kosong terbaca `NULL` (tak terbatas).
- Pembaruan paket hanya mencatat audit `plan.updated` bila ada nilai yang berubah.

## 4. Belum terbukti

1. Tes mengandalkan form teks (`"on"`, string kosong) untuk boolean dan batas kosong; perilaku form JSON dari browser
   perlu dicoba sekali di halaman `/platform/plans/create`.
2. `npm run types:check` untuk `PlanForm.tsx` (tipe `setData` dengan kunci gabungan dan `transform`).

## 5. Patch berikutnya

2. `subscriptions` dan `subscription_histories`, status tenant, dan trial (keputusan terbuka 15 di blueprint).
3. Middleware subscription, termasuk tenant `suspended`.
4. `attachments` menggantikan `payment_proofs`, lalu invoice platform dan unggah bukti pembayaran.
5. Verifikasi manual, expiry, dan grace period.
6. Dashboard Super Admin dan manajemen tenant.
