# Hasil uji asap staging, 15 Desember 2026

Runbook: `docs/staging-smoke-test.md`. Dijalankan oleh pemilik proyek.

## Lingkungan (penting untuk membaca hasilnya)

Ini **staging tiruan di komputer pemilik** (cara A), bukan server sungguhan:

- Windows, PostgreSQL dari Laragon (klien `psql` 18.2), database `empatra_staging` dengan tiga role sesuai `docs/database-production.md`
  (`empatra_owner`, `empatra_runtime`, `empatra_app`).
- Migrasi dijalankan sebagai `empatra_owner` (16 migrasi). Aplikasi (web, worker, Vite lewat `npm run dev`) dijalankan dengan
  `DATABASE_URL` milik `empatra_runtime`; seeder juga dijalankan sebagai role itu.
- Tidak diuji: biner rilis Linux, `APP_ENV=production`, cron `schedule:run`, penyimpanan berkas yang bertahan setelah deploy,
  tiga proses dari satu direktori di server. Semuanya masuk `docs/final-test-checklist.md`.

## Hasil

| Butir | Hasil | Catatan |
|---|---|---|
| Prasyarat | OK | role dan database dibuat, 16 migrasi berjalan, seed berhasil sebagai `empatra_runtime` |
| A1 sampai A8 | OK | semua sesuai harapan; `empatra_owner` ber-`inherit = t` memang tidak dipersoalkan |
| A9 | Artefak skrip | 0, karena skrip lama dijalankan sebagai pemilik tanpa scope (pemilik pun tunduk pada RLS yang dipaksa). Pembandingnya, B3, menunjukkan 1. Dikoreksi di patch 12.1 |
| A10 sampai A14 | OK | semua kosong; `failed_jobs = 0` |
| B1 sampai B9 | OK | role runtime tanpa hak istimewa; 0 baris tanpa scope; scope platform hanya membuka baris platform; baris tenant di luar scope ditolak RLS; audit tidak bisa diubah atau dihapus (`UPDATE 0`, `DELETE 0`); role tenant ditolak pada tabel platform |
| C1 sampai C5 | OK (bukti: audit) | 10 entri audit tercatat dengan `tenant_id` kosong: `subscription.trial_started` (2), `plan.created`, `tenant.created`, `platform_settings.updated`, `invoice.issued`, `payment.submitted`, `payment.verified`, `tenant.suspended`, `tenant.reactivated`. Aksi tenant (penerbitan invoice, kiriman bukti) berhasil ditulis dengan role runtime |
| C6 sampai C11 | Dilaporkan aman oleh pemilik | tanpa keluaran terlampir; jika perlu dibuktikan, ulangi di server sungguhan (lihat checklist) |

Nomor `id` audit yang meloncat (2 dan 3) berasal dari percobaan `INSERT` di skrip B (B4 dan B5), yang dibatalkan: nomor urut
PostgreSQL tidak ikut dibatalkan.

## Kesimpulan

Kriteria yang menahan Phase 3 (A3 sampai A6, B3 sampai B8) terpenuhi. Kebijakan isolasi tenant, kebijakan baca audit platform
(patch 10), dan hak tabel terbukti bekerja dengan role database yang dipakai production. Phase 2 dinyatakan selesai.

Pemilik menunda uji menyeluruh ke akhir proyek; daftar yang ditunda ada di `docs/final-test-checklist.md`.
