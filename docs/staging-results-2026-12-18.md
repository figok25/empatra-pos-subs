# Hasil uji staging Phase 3, 18 Desember 2026

Runbook: `docs/staging-smoke-test.md` (A15 sampai A17, B10 sampai B21, bagian E; A3 sampai A8 dengan nilai terbaru). Dijalankan oleh
pemilik proyek. Berkas keluaran mentah (`hasil-owner.txt`, `hasil-runtime.txt`) dan cadangan database disimpan pemilik di luar repo
(`D:\Proyek\staging-hasil`).

## Lingkungan (penting untuk membaca hasilnya)

Sama dengan 15 Desember: **staging tiruan di komputer pemilik** (cara A), bukan server sungguhan.

- Windows (Cmder dari Laragon), PostgreSQL Laragon dengan klien `psql` 18.2, database `empatra_staging` milik `empatra_owner`, dan
  tiga role `empatra_owner`, `empatra_runtime`, `empatra_app`.
- Database sudah berisi data Phase 2 (16 migrasi). Migrasi patch 3.1 sampai 3.6 dijalankan sebagai `empatra_owner` ke database yang
  berisi itu (jalur upgrade), lalu `cargo run -- migrate` mengonfirmasi "No pending migrations found"; `select count(*) from
  migrations` bernilai 28.
- Aplikasi (`npm run dev`) dijalankan dengan `DATABASE_URL` milik `empatra_runtime`.
- Dua tenant uji: Toko A (paket Mini: batas produk 3, batas user 3, dua outlet aktif, fitur Member mati; tenant id 5) dan satu tenant
  lain untuk uji isolasi.
- Tidak diuji: biner rilis Linux, `APP_ENV=production`, cron `schedule:run`, ukuran data produksi, dua koneksi sungguhan pada
  klik ganda. Semuanya tetap di `docs/final-test-checklist.md`.

## Hasil

| Butir | Hasil | Catatan |
|---|---|---|
| Prasyarat | OK | 28 migrasi, skema dari jalur upgrade |
| A1 sampai A8 | OK | 3 role; `empatra_runtime` anggota `empatra_app`; 11 tabel `rls=t force=t`; 13 kebijakan; `empatra_app` memegang hak sesuai rancangan (`audit_logs` dan `product_price_changes` hanya `INSERT,SELECT`) dan tidak ada hak atas `users`; 23 tabel untuk `empatra_runtime`; 3 indeks pengaman; 28 migrasi |
| A9 sampai A14 | OK | `platform_rows` 12 sama dengan B3; A10 sampai A13 kosong; `failed_jobs = 0` |
| A15 | OK | tepat `invoices`, `platform_payments`, `subscriptions`, `users` |
| A16 | OK | 11 indeks `*_tenant_id_id_unique` |
| A17 | OK | enam kunci asing gabungan, sesuai daftar |
| B1 sampai B9 | OK | seperti 15 Desember: role runtime tanpa hak istimewa, 0 baris tanpa scope, audit tidak bisa diubah atau dihapus |
| B10 sampai B12 | OK | data dua tenant uji terisi di sepuluh tabel bisnis oleh role tenant |
| B13 | OK | semua kolom `1`, `outlet_tenant_b = 0` |
| B14 sampai B19 | OK | sepuluh galat yang diharapkan muncul tepat pada baris skrip yang direncanakan (RLS, dua kunci asing gabungan, duplikat, dua `permission denied` pada riwayat harga, `permission denied` pada `users`, RLS tanpa scope) |
| B19, B20 | OK | tanpa scope dan sebagai `empatra_runtime` sendiri, semua tabel bisnis 0 baris |
| B21 | OK | `UPDATE 1`, `UPDATE 0`, tenant A aktif 0, tenant B aktif 1 |
| E1 Outlet dan batas paket | OK | spanduk batas paket; satu outlet dinonaktifkan lalu yang lain ditambah (data: tiga outlet, dua aktif, batas dua) |
| E2 Gudang | OK | "Gudang ini masih menjadi gudang default outlet Outlet 1, Outlet 2, Outlet 3. Ganti gudang default outlet itu lebih dulu." |
| E3 Produk | OK | produk di atas batas ditolak ("Batas produk paket Mini sudah tercapai (3)…"); `product_price_changes` bertambah satu per perubahan harga (3 menjadi 4) |
| E4 Supplier dan Member | OK | `SUP-000001` dan `SUP-000002`; `/admin/members` pada paket Mini menampilkan 403 Indonesia "Fitur Member tidak tersedia di paket Anda…" |
| E5 Akun kasir | Dilaporkan aman oleh pemilik | spanduk "Batas user paket Mini sudah tercapai (3)…" terlampir; isi `audit_logs` untuk `user.*` tidak dilampirkan |
| E6 Isolasi | OK (bukti: 404) | halaman 404 Indonesia untuk alamat milik tenant lain |
| E7 Klik ganda | Dilaporkan aman oleh pemilik | tanpa keluaran jumlah baris; bukan bukti dua koneksi sungguhan |

Celah nomor `id` (gudang dan supplier dimulai dari 2) berasal dari data uji B11 yang dibatalkan: nomor urut PostgreSQL tidak ikut
dibatalkan.

## Temuan

- Tidak ada temuan baru dari uji ini. Satu hal tetap terbuka dari patch 3.7: `empatra_runtime` memegang hak penuh pada tabel
  tambah-saja (A6 memperlihatkan `DELETE,INSERT,SELECT,UPDATE` pada `product_price_changes`), sedangkan role tenant tidak (A5).
  Diputuskan di Phase 4 (daftar uji akhir no. 23, keputusan 12 di `docs/phase-4-proposal.md`).
- Halaman 403 fitur paket belum punya tautan ke Tagihan (hanya "Kembali" dan "Ke beranda"); itu bagian patch 4.0.

## Kesimpulan

Kriteria yang menahan Phase 4 (A3 sampai A5, A15 sampai A17, B11 sampai B20) terpenuhi pada role database yang dipakai production.
Isolasi tenant untuk sepuluh tabel bisnis dan kunci asing gabungan terbukti pada staging tiruan. Phase 3 dinyatakan selesai; Phase 4
boleh dimulai setelah keputusan di `docs/phase-4-proposal.md` disetujui.
