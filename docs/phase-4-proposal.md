# Usulan Pembukaan Phase 4: Inventory & Transactions

Status: usulan, belum disetujui. Keputusan di bagian 4 harus dikonfirmasi pemilik proyek di awal sesi Phase 4, satu per satu
atau sekaligus dengan "setuju". Bila ada konflik, bagian "Keputusan" di `docs/phase-4-report.md` (nanti) mengalahkan usulan ini
dan blueprint v1.

## 1. Tujuan

Blueprint bagian 12, Phase 4: ledger stok, penyesuaian stok, pembelian dan penerimaannya, pengeluaran, penjualan dan
pembayarannya, struk, riwayat transaksi, serta void/reversal. Keluarannya: proses bisnis POS berjalan dari ujung ke ujung.
Jurnal akuntansi dan laporan adalah Phase 5; Phase 4 hanya menyimpan data sumber yang rapi dan tidak bisa diubah sembarangan.

## 2. Titik awal dari Phase 3

- Sepuluh tabel tenant dengan RLS dipaksa, kunci asing gabungan, dan pola aksi yang sudah dipakai berulang (`docs/phase-3-report.md`
  bagian 2a). Stok, dokumen, dan pembayaran memakai pola yang sama tanpa penemuan ulang.
- Master siap dipakai: outlet dengan gudang default, gudang, kategori, satuan, produk (SKU, barcode, harga beli dan jual, stok
  minimum), supplier, member, dan kasir yang ditugaskan ke outlet. Stok belum ada; produk hanya menyimpan stok minimum.
- `tenant_counters` sudah menghasilkan kode berurutan di bawah `lock_tenant` (pola yang sama dibutuhkan nomor dokumen blueprint 7.6).
- `PlanLimits` menegakkan batas paket. Paket belum membatasi jumlah transaksi dan Phase 4 tidak menambah batas baru.
- Panel `/kasir` sudah menampilkan outlet yang ditugaskan; layar penjualan belum ada.
- 287 test lulus. Test konkurensi dengan dua koneksi belum ada (daftar uji akhir no. 2, 10, 16, 21): semuanya baru membuktikan urutan
  aksi dalam satu transaksi.

## 3. Syarat sebelum mulai

1. **Disarankan:** jalankan uji staging Phase 3 (`docs/staging-smoke-test.md`: A15 sampai A17, B10 sampai B21, bagian E). Skripnya
   sudah lulus di PostgreSQL sandbox dengan role sungguhan, tetapi belum di staging pemilik. Phase 4 menambah tabel yang menyangkut
   uang dan stok, jadi isolasi tenant pada role runtime sebaiknya terbukti lebih dulu. Kegagalan A3 sampai A5, A15 sampai A17, atau
   B11 sampai B20 menahan patch 4.1.
2. Keputusan di bagian 4, terutama 1, 2, 5, dan 7, karena menentukan bentuk tabel yang sulit diubah setelah berisi data.

## 4. Keputusan yang perlu dikonfirmasi

Tiap keputusan memuat rekomendasi saya.

1. **Ledger stok dan saldo.** Dua tabel tenant: `stock_movements` (tambah-saja: gudang, produk, jenis, jumlah bertanda, dokumen sumber,
   pembuat, waktu) dan `stocks` (saldo per gudang dan produk, satu baris unik). Setiap mutasi menulis keduanya dalam satu transaksi.
   `stocks.quantity` diberi `CHECK (quantity >= 0)` sebagai penjaga terakhir stok negatif (blueprint 7.1), dan test menjaga
   invarian "jumlah mutasi = saldo". *Rekomendasi: ya.* Alternatif menghitung saldo dari jumlah mutasi dengan cepat menjadi lambat dan
   sulit dikunci.
2. **Kunci stok.** Mutasi mengunci baris `stocks` yang terkait dengan `lock_for_update` (hanya ada di `db::table(...)`), diurutkan
   menurut `product_id` supaya dua transaksi yang menyentuh produk sama tidak saling menunggu bersilang (deadlock). Dilakukan di
   dalam `within_tenant` setelah `lock_tenant` hanya bila perlu (pembuatan nomor dokumen). *Rekomendasi: ya.* Patch 4.1 sekaligus
   membuat pola test dua koneksi sungguhan (dua kasir menjual stok terakhir, blueprint 11.3), dan memakainya ulang untuk no. 2, 10,
   16, dan 21 di daftar uji akhir.
3. **Penyesuaian stok.** Dokumen sendiri dengan alasan wajib dan daftar item, langsung final (tanpa draft), menulis mutasi `adjustment`
   dan entri audit. *Rekomendasi: ya.* Stok awal tenant baru dimasukkan lewat penyesuaian dengan alasan "stok awal".
4. **Nomor dokumen.** `SAL-2026-000001`, `PUR-...`, `EXP-...`, `ADJ-...` lewat `tenant_counters` per jenis dan tahun, tahun menurut
   zona waktu WIB. *Rekomendasi: ya.* Pertanyaan: apakah nomor mengulang dari 1 tiap tahun (rekomendasi, sesuai contoh blueprint)?
5. **Pembelian.** Status dokumen (`draft`, `received`, `voided`) dipisah dari status pembayaran (`unpaid`, `partially_paid`, `paid`).
   Hanya penerimaan yang menambah stok. Pembayaran pembelian disimpan sebagai baris tersendiri; hutang supplier di Phase 4 hanya
   berupa saldo sederhana (total dikurangi dibayar), jurnalnya di Phase 5. Retur pembelian ditunda. *Rekomendasi: ya.*
6. **Penjualan.** Lunas saat transaksi (tunai, transfer bank, QRIS manual, kartu atau lain, hanya dicatat). Item menyimpan snapshot
   nama, SKU, harga, dan satuan (blueprint 7.2). Gudang sumber adalah gudang default outlet; outlet tanpa gudang default tidak bisa
   berjualan (pesan jelas di layar kasir). Kasir yang punya beberapa outlet memilih satu outlet saat membuka layar kasir, dan
   pilihan itu disimpan di sesi. Piutang dan pembayaran sebagian ditunda sesuai blueprint 4.3 C. *Rekomendasi: ya.*
7. **Finalisasi sekali jalan (idempotensi).** Layar kasir membuat satu kunci acak per transaksi; penjualan menyimpannya dengan indeks
   unik `(tenant_id, kunci)`. Kirim ulang (klik ganda, jaringan putus) mengembalikan transaksi yang sama, bukan transaksi kedua
   (blueprint 11.3: "request finalisasi diulang"). *Rekomendasi: ya.*
8. **Void dan reversal.** Hanya admin tenant; alasan wajib. Dokumen asli tetap ada dengan status `voided`, stok dikembalikan lewat
   mutasi pembalik (bukan menghapus mutasi), pembayaran dicatat dibatalkan, audit ditulis. Kasir tidak bisa void. Void dokumen yang
   stoknya sudah terpakai (misalnya pembelian yang barangnya sudah terjual) ditolak bila saldo akan negatif. Void tanpa batas waktu
   sampai Phase 5 menutup periode. *Rekomendasi: ya.*
9. **Pengeluaran.** Kategori pengeluaran per tenant (tabel sendiri, dinonaktifkan seperti master lain), nominal, metode pembayaran,
   outlet; final tidak bisa diubah, koreksi lewat void. Lampiran bukti ditunda karena penyimpanan berkas per tenant belum dirancang
   (sama dengan foto produk, `docs/phase-3-proposal.md` butir 12). Akun kas dan bank menunggu Phase 5; Phase 4 hanya mencatat metode.
   *Rekomendasi: ya.*
10. **Struk.** Halaman HTML dengan gaya cetak 58 mm dan 80 mm, dibuka dari riwayat transaksi dan setelah penjualan, dicetak dari
    browser. Tanpa integrasi printer thermal langsung dan tanpa PDF. *Rekomendasi: ya.*
11. **Butir tertunda dari Phase 3 yang diputuskan sekarang:**
    - *No. 13, gudang berstok:* menonaktifkan gudang ditolak selama ada saldo lebih dari nol (pesan menyebut jumlah produk), mengikuti
      D56 untuk gudang default. *Rekomendasi: ya.*
    - *No. 14, SKU terpakai:* SKU dan satuan produk terkunci setelah produk muncul di dokumen mana pun (snapshot menjaga riwayat, tetapi
      satuan mengubah arti jumlah); nama, kategori, dan harga tetap boleh diubah. *Rekomendasi: ya.*
    - *No. 12, job tenant:* Phase 4 tidak menambah job tenant. Bila Phase 5 menambah satu (misalnya peringatan stok minimum), job itu
      wajib memeriksa `TenantAccess` seperti `billing:expire`. Butir tetap Ditunda dan pindah ke Phase 5.
    - *No. 17, riwayat member:* halaman ubah member menampilkan jumlah transaksi, total belanja, dan transaksi terakhir dari
      penjualan, dan layar kasir bisa mencari member (hanya bila paket punya fitur Member). *Rekomendasi: ya.*
    - *No. 18, rekening supplier:* tetap ditunda. Phase 4 tidak menggerakkan uang lewat aplikasi (pembayaran pembelian hanya dicatat),
      jadi rekening cukup menjadi catatan teks biasa yang hanya terlihat admin. Enkripsi kolom diputuskan di Phase 6 bersama kebijakan
      retensi (no. 7). *Rekomendasi: tunda.*
12. **Hak tabel pada tabel tambah-saja (no. 23).** Putuskan sekali untuk `product_price_changes` dan `stock_movements`: cabut hak
    `UPDATE` dan `DELETE` dari `empatra_runtime` pada tabel itu di migrasinya, atau andalkan RLS tanpa scope seperti sekarang.
    *Rekomendasi: cabut.* Itu satu pernyataan `REVOKE` di migrasi dan satu blok di skrip staging; biaya kecil untuk menutup jalur
    yang seharusnya tidak ada. (Default privileges memberi hak ke tabel yang dibuat belakangan, jadi pencabutan harus ada di
    migrasi tiap tabel tambah-saja.)
13. **Layar kasir.** Pencarian produk lewat nama, SKU, atau barcode (pemindai barcode bekerja sebagai papan ketik), keranjang,
    pilih member, pilih metode bayar, jumlah dibayar dan kembalian, tombol Bayar. Tidak ada mode offline di Phase 4. Daftar uji akhir
    no. 15 (pencarian pada puluhan ribu produk) diukur sebelum layar kasir dianggap selesai. *Rekomendasi: ya.*
14. **Navigasi dan tautan paket (tambahan antarmuka, dari catatan sesi 3.7).**
    - *Menu admin dikelompokkan:* menu sekarang datar dengan 11 butir (Dashboard, Kasir, tujuh master, Akun kasir, Tagihan). Phase 4 menambah
      Stok, Pembelian, Pengeluaran, Penjualan, Penyesuaian stok, dan Riwayat, sehingga menu datar menjadi 17 butir. Usulan: kelompok **Master** (Outlet, Gudang, Kategori, Satuan, Produk, Supplier, Member), **Transaksi**
      (Kasir, Penjualan, Pembelian, Pengeluaran, Stok dan penyesuaian, Riwayat), dan **Sistem** (Akun kasir, Tagihan), dengan Dashboard
      tetap di atas, dengan kelompok yang
      lipat di layar sempit. Dikerjakan sebagai patch 4.0 yang kecil dan hanya frontend, sebelum menu bertambah.
    - *Tautan ke Tagihan pada halaman 403 fitur paket:* halaman galat yang kini berpesan "Fitur Member tidak tersedia di paket Anda. Perpanjang atau
      pilih paket yang menyertakannya." mendapat tombol "Lihat paket"
      ke Tagihan, hanya untuk admin tenant (kasir hanya melihat "Hubungi admin usaha Anda"). Ikut patch 4.0.
    *Rekomendasi: ya untuk keduanya.*

## 5. Rencana patch

Satu patch kecil per langkah, tiap patch dengan test lintas tenant dan bukti RLS lewat `SET LOCAL ROLE empatra_app`, serta (mulai 4.1)
test konkurensi dengan dua koneksi untuk jalur yang memakai kunci.

| Patch | Isi |
|---|---|
| 4.0 | Menu admin dikelompokkan (Master, Transaksi, Sistem) dan tautan "Lihat paket" pada halaman 403 fitur paket. Frontend saja |
| 4.1 | **Ledger stok:** `stocks`, `stock_movements` (tambah-saja), kunci stok berurut, pola test dua koneksi, halaman Stok (saldo per gudang, indikator stok minimum), aturan gudang berstok (no. 13) |
| 4.2 | **Penyesuaian stok** dan **nomor dokumen** (`ADJ-`, dasar untuk jenis lain lewat `tenant_counters`) |
| 4.3 | **Pengeluaran:** kategori pengeluaran, dokumen final, void |
| 4.4 | **Pembelian:** draft, penerimaan (stok bertambah), pembayaran pembelian, saldo hutang sederhana, void |
| 4.5 | **Penjualan (inti):** finalisasi atomik, snapshot item, pembayaran, kunci idempotensi, aturan SKU terkunci (no. 14), tanpa layar |
| 4.6 | **Layar kasir:** pencarian produk dan member, keranjang, pembayaran, struk |
| 4.7 | **Riwayat transaksi** dan **void/reversal** untuk penjualan, riwayat di halaman member (no. 17) |
| 4.8 | Laporan Phase 4, perluasan runbook staging untuk tabel transaksi, usulan Phase 5 |

## 6. Risiko

- **Stok negatif lewat balapan.** Dua kasir menjual stok terakhir bersamaan. Penjagaan berlapis: kunci baris `stocks`, pemeriksaan di
  aksi, dan `CHECK (quantity >= 0)`. Dibuktikan test dua koneksi (4.1), bukan hanya urutan dalam satu transaksi.
- **Deadlock.** Penjualan dengan banyak item mengunci banyak baris. Urutan kunci tetap menurut `product_id`; test dengan dua penjualan
  yang itemnya terbalik urutannya.
- **Posting ganda.** Klik ganda dan kirim ulang pada finalisasi. Kunci idempotensi (keputusan 7) dan status dokumen diperiksa di bawah
  kunci.
- **Ukuran data.** `stock_movements` dan item penjualan tumbuh paling cepat. Indeks `(tenant_id, product_id, created_at)` dan
  `(tenant_id, document_type, document_id)` dibuat sejak awal; daftar uji akhir no. 4 dan 15 diperluas ke tabel ini.
- **Uang dan pembulatan.** Semua jumlah memakai `Decimal` dengan skala tetap (harga dua desimal, jumlah tiga desimal, seperti Produk).
  Pembulatan total dilakukan satu kali di aksi dan disimpan, bukan dihitung ulang saat ditampilkan.
- **Phase 5 menyentuh data Phase 4.** Jurnal dibuat dari dokumen yang sudah final. Dokumen Phase 4 menyimpan semua yang dibutuhkan
  (metode bayar, outlet, kategori pengeluaran, harga beli saat penerimaan) supaya Phase 5 tidak perlu mengubah tabel transaksi.
- **Ukuran fase.** Delapan patch bernomor ditambah patch 4.0 dan penutup; sama seperti Phase 3, tiap patch harus bisa diuji di browser
  sebelum yang berikutnya.

## 7. Definisi selesai untuk tiap patch

`cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `npm ci`, `npm run check:fix`, `npm run types:check`, `npm run check`,
`npm run build`, lalu `cargo test --no-fail-fast` lulus; test lintas tenant dan bukti RLS ada; test dua koneksi ada untuk jalur yang
mengunci; pesan validasi berbahasa Indonesia dengan label sama dengan formulir; migrasi diuji di database kosong dan berisi; tabel baru
ditambahkan ke skrip staging (A3 sampai A5, A15 sampai A17, blok B baru); `docs/phase-4-report.md`, `docs/final-test-checklist.md`,
dan `docs/production-notes.md` diperbarui; daftar uji browser disertakan.
