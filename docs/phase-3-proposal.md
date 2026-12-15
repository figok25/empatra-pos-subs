# Usulan Pembukaan Phase 3: Master Data

Status: usulan, belum disetujui. Keputusan di bagian 4 harus dikonfirmasi pemilik proyek di awal sesi Phase 3,
satu per satu atau sekaligus dengan "setuju".

## 1. Tujuan

Blueprint bagian 12, Phase 3: outlet, gudang, kategori, satuan, produk, member, supplier, user kasir, dan penugasan
kasir ke outlet. Keluarannya: data dasar tenant siap dipakai. Tidak ada stok, transaksi, atau laporan (Phase 4 dan 5).

## 2. Titik awal dari Phase 2

- Tenant dan akses langganan sudah ada (`TenantAccess`, middleware, penangguhan). Admin tenant punya panel `/admin`.
- Paket sudah menyimpan batas dan fitur, tetapi **belum ada yang menegakkannya**: `max_outlets`, `max_users`,
  `max_products`, `has_members`, `has_export`. Phase 3 adalah tempat menegakkan tiga batas dan `has_members`.
- Hanya `audit_logs` yang memakai RLS. Tabel bisnis pertama datang di Phase 3, jadi Phase 3 adalah pembuktian pertama pola
  di `docs/tenant-isolation.md` pada tabel bisnis sungguhan, dengan role `empatra_runtime`.
- `users` tidak ber-RLS (login perlu membacanya). Pengelolaan user kasir harus memfilter `tenant_id` secara eksplisit dan
  diuji lintas tenant.
- Polanya sudah ada untuk dipakai ulang: kunci baris (`lock_tenant`, `lock_invoice`), galat domain dengan pesan Indonesia
  yang kembali ke formulir sebagai spanduk, pesan validasi per aturan dengan label sama dengan formulir (D42, D44), halaman
  daftar yang tautan halamannya dibuat di frontend (D39).

## 3. Syarat sebelum mulai

Uji asap staging (`docs/staging-smoke-test.md`) lulus. Kegagalan A3 sampai A6 atau B3 sampai B8 menahan Phase 3.

**Terpenuhi** pada 15 Desember 2026 (staging tiruan; `docs/staging-results-2026-12-15.md`). Uji menyeluruh di server sungguhan
ditunda ke akhir proyek (`docs/final-test-checklist.md`); Phase 3 menambahkan butir ke daftar itu, tidak menunggunya.

## 4. Keputusan yang perlu dikonfirmasi

1. **Pola tabel tenant.** Setiap tabel bisnis: `tenant_id` wajib, RLS aktif dan dipaksa, kebijakan select, insert, update, delete
   berdasarkan `app.tenant_id`, hak hanya ke `empatra_app`, indeks unik `(tenant_id, kode)`. Untuk menghindari menyalin SQL di tiap
   migrasi, usul satu helper migrasi yang memasang pola itu. Akses data hanya lewat `within_tenant`.
2. **Kode, bukan slug.** Semua pengenal buatan pengguna disebut "kode" di layar. Kode outlet dan SKU produk wajib diisi
   pengguna. Kode member dan supplier dibuat otomatis (`MBR-000001`, `SUP-000001`, penghitung per tenant yang dikunci seperti
   nomor invoice), supaya pengguna non-developer tidak perlu memikirkannya; boleh diubah selama belum dipakai.
3. **Tidak ada hapus di Phase 3.** Semua data master hanya bisa dinonaktifkan, tidak dihapus (blueprint: data yang sudah
   dipakai tidak boleh dihapus, dan belum ada transaksi yang menunjukkan mana yang "sudah dipakai"). Hapus untuk data yang
   belum dipakai dipertimbangkan di Phase 4.
4. **Batas paket.** Batas dihitung dari data yang **aktif**. Membuat atau mengaktifkan kembali diperiksa di bawah kunci baris
   tenant (pola D41), jadi klik ganda tidak melewati batas. Tenant yang turun paket tidak kehilangan data: yang berlebih
   tetap ada, tetapi tenant tidak bisa menambah atau mengaktifkan lagi sampai jumlah aktifnya di bawah batas. Pesan
   galatnya menyebut batas dan paket, dengan tombol "Perpanjang atau pilih paket".
5. **Fitur paket.** Tenant tanpa `has_members` tidak melihat menu Member, dan alamatnya menjawab halaman "Fitur ini tidak
   tersedia di paket Anda". `has_export` baru dipakai di Phase 5.
6. **User kasir.** Dibuat dan dinonaktifkan oleh admin tenant. Kata sandi awal diisi admin (belum ada email), dan admin bisa
   mengatur ulangnya. User yang dinonaktifkan tidak bisa masuk. Batas `max_users` menghitung admin dan kasir yang aktif.
7. **Penugasan kasir.** Satu kasir boleh ditugaskan ke beberapa outlet. Kasir hanya melihat outlet yang ditugaskan (blueprint
   4.2). Kasir tanpa penugasan melihat pesan "Belum ditugaskan ke outlet" di panel kasir.
8. **Harga dan riwayatnya.** Produk menyimpan harga beli default dan harga jual sekarang. Setiap perubahan harga menambah satu
   baris di riwayat harga (tidak bisa diubah), sesuai aturan blueprint "perubahan harga harus memiliki jejak".
9. **Stok belum ada.** Phase 3 hanya menyimpan stok minimum pada produk. Stok per gudang dan mutasinya adalah Phase 4 (ledger).
10. **Satuan sederhana.** Nama dan singkatan per tenant, tanpa konversi satuan (di luar MVP).
11. **Daftar dan pencarian.** Semua daftar berhalaman 25 baris dengan pencarian nama atau kode, memakai satu komponen
    bersama. Ini juga menutup catatan "daftar tidak berhalaman" di `docs/production-notes.md` bagian 7 untuk data baru.
12. **Ditunda.** Foto produk (penyimpanan per tenant belum dirancang), impor CSV, dan halaman riwayat aktivitas untuk admin tenant.
13. **Navigasi.** Tab Master di panel admin sesuai blueprint 4.2, memakai bahasa Indonesia tanpa istilah teknis.

## 5. Rencana patch

Satu patch kecil per langkah, tiap patch dengan test lintas tenant dan bukti RLS memakai `SET LOCAL ROLE empatra_app`.

| Patch | Isi |
|---|---|
| 3.1 | Pola tabel tenant dan helper migrasi, komponen daftar berhalaman, layanan batas paket, **Outlet** (CRUD, nonaktifkan, batas `max_outlets`) |
| 3.2 | **Gudang** dan gudang default outlet |
| 3.3 | **Kategori** dan **Satuan** |
| 3.4 | **Produk** (SKU dan barcode unik per tenant, riwayat harga, batas `max_products`) |
| 3.5 | **Supplier** dan **Member** (kode otomatis, fitur `has_members`) |
| 3.6 | **User kasir** dan **penugasan ke outlet** (batas `max_users`, nonaktifkan, atur ulang kata sandi) |
| 3.7 | Laporan Phase 3, tambahan runbook staging untuk tabel bisnis, usulan Phase 4 |

## 6. Risiko

- **Isolasi tenant pada tabel pertama.** Lokal dan test berjalan sebagai superuser; bukti RLS wajib lewat role `empatra_app`,
  dan hak tabel baru wajib diberikan di migrasinya sendiri.
- **Pengelolaan user tanpa RLS.** Satu query tanpa filter tenant bisa membocorkan user tenant lain. Setiap query user di panel
  admin lewat satu fungsi yang memfilter tenant, dengan test "tenant lain mendapat 404".
- **Balapan batas paket.** Dua permintaan serentak bisa melewati batas bila pemeriksaan tidak di bawah kunci.
- **Ukuran.** Phase 3 enam tabel dan satu pivot; tetap satu patch per langkah supaya tiap langkah bisa diuji di browser.

## 7. Definisi selesai untuk tiap patch

`cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test --no-fail-fast`, `npm run check:fix`,
`npm run types:check`, `npm run check` lulus; test lintas tenant dan bukti RLS ada; pesan validasi berbahasa Indonesia dengan
label sama dengan formulir; migrasi diuji di database kosong dan berisi; `docs/phase-3-report.md` dan
`docs/production-notes.md` diperbarui; daftar uji browser disertakan.
