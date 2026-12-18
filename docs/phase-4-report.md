# Laporan Phase 4: Inventory & Transactions

Dokumen hidup, diperbarui di tiap patch. Bila ada konflik, bagian "Keputusan" di sini mengalahkan `docs/phase-4-proposal.md` dan
blueprint v1. Phase 3 sudah di `main` (commit `735617f` dan `ee48508`); Phase 4 dibuka 19 Desember 2026.

## 1. Patch

| Patch | Isi | Test | Status |
|---|---|---|---|
| 4.0 | Menu admin dikelompokkan (Dashboard, Master, Transaksi, Sistem; lipat di layar sempit); tombol "Lihat paket" pada halaman 403 fitur paket (admin tenant), "Hubungi admin usaha Anda" untuk kasir; peran pengguna dibagikan sebagai prop Inertia `role` | 287 lulus (tanpa test baru; satu test diperluas) | Menunggu uji pemilik |
| 4.1 | Ledger stok | | Belum |
| 4.2 | Penyesuaian stok dan nomor dokumen | | Belum |
| 4.3 | Pengeluaran | | Belum |
| 4.4 | Pembelian | | Belum |
| 4.5 | Penjualan (inti) | | Belum |
| 4.6 | Layar kasir dan struk | | Belum |
| 4.7 | Riwayat dan void | | Belum |
| 4.8 | Laporan, runbook staging, usulan Phase 5 | | Belum |

## 2. Keputusan (disetujui pemilik, 19 Desember 2026)

Keputusan 1 sampai 14 proposal disetujui dengan empat koreksi dan empat tambahan di bawah. Penomoran: D85 sampai D98 untuk
keputusan 1 sampai 14 proposal, D99 sampai D102 untuk tambahan.

- **D85** Ledger stok: `stocks` (saldo per gudang dan produk, `CHECK (quantity >= 0)`) dan `stock_movements` (tambah-saja);
  jumlah `numeric(14,3)`; invarian "jumlah mutasi = saldo" dijaga test.
- **D86** Kunci stok: baris `stocks` dikunci dengan `lock_for_update` berurutan menurut `product_id`. **Koreksi:** `lock_tenant`
  tidak dipakai untuk nomor dokumen (lihat D88). Urutan kunci tetap di semua jalur: stok (menurut `product_id`), lalu nomor
  dokumen. Pola test dua koneksi dibangun di 4.1.
- **D87** Penyesuaian stok: dokumen sendiri, alasan wajib, langsung final; stok awal lewat penyesuaian "stok awal".
- **D88** Nomor dokumen `SAL-/PUR-/EXP-/ADJ-<tahun>-<6 digit>`, mengulang tiap tahun (WIB). **Koreksi:** nomor diambil lewat
  `tenant_counters` (nama penghitung per jenis dan tahun, mis. `sale-2026`) tanpa `lock_tenant`: upsert penghitung mengunci
  barisnya sendiri. Nomor diambil paling akhir di transaksi (kunci ditahan sampai commit); nomor ikut transaksi sehingga tanpa
  lubang bila transaksi batal.
- **D89** Pembelian: status dokumen (`draft`, `received`, `voided`) dipisah dari status bayar; pembayaran per baris; hutang =
  total dikurangi dibayar; retur ditunda.
- **D90** Penjualan: lunas saat transaksi; snapshot nama, SKU, harga, satuan; gudang sumber = gudang default outlet; admin
  dan kasir memilih outlet (admin: semua outlet aktif, kasir: yang ditugaskan; sudah demikian di `/kasir`).
- **D91** Idempotensi finalisasi: kunci acak per transaksi, indeks unik `(tenant_id, kunci)`.
- **D92** Void: hanya admin tenant, alasan wajib, mutasi pembalik, pembayaran dicatat dibatalkan (termasuk pembayaran pembelian),
  ditolak bila saldo stok akan negatif.
- **D93** Pengeluaran: kategori per tenant, final tidak bisa diubah, koreksi lewat void; lampiran bukti ditunda.
- **D94** Struk: halaman HTML gaya cetak 58 dan 80 mm, dicetak dari browser; tanpa printer thermal langsung dan tanpa PDF.
- **D95** Butir tertunda Phase 3: no. 13 (gudang berstok tidak bisa dinonaktifkan), no. 14 (SKU dan satuan terkunci setelah dipakai),
  no. 17 (riwayat member dan pencarian member di kasir) diputuskan sekarang; no. 12 (job tenant) pindah ke Phase 5; no. 18
  (rekening supplier) tetap ditunda.
- **D96** Tabel tambah-saja: hak `UPDATE` dan `DELETE` `empatra_runtime` dicabut di migrasi `product_price_changes` dan
  `stock_movements`. **Koreksi:** `REVOKE` dibungkus pemeriksaan `pg_roles` karena `empatra_runtime` tidak ada di database lokal
  dan test; buktinya hanya di skrip staging (bukan test Rust). Di dalam `within_tenant` aplikasi sudah berjalan sebagai
  `empatra_app` yang hanya punya `SELECT` dan `INSERT`.
- **D97** Layar kasir: pencarian nama, SKU, barcode; keranjang; member; metode bayar; kembalian; tanpa mode offline; pencarian
  puluhan ribu produk diukur sebelum selesai (daftar uji akhir no. 15).
- **D98** Menu admin dikelompokkan dan tautan "Lihat paket" (patch 4.0).
- **D99** Phase 4 tanpa diskon, pajak, dan biaya tambahan (total = subtotal); kolomnya ditambahkan saat fitur dibuat.
  **Permintaan pemilik:** pajak dapat diatur, kemungkinan per produk saat produk dibuat atau diubah, dan tampil di struk
  (daftar uji akhir no. 24).
- **D100** Pesan footer struk: kolom teks `receipt_footer` pada outlet (patch 4.6); logo ditunda.
- **D101** Riwayat kasir: kasir hanya melihat transaksinya sendiri dan tidak bisa void.
- **D102** Ekspor CSV/XLSX ditunda ke Phase 5 bersama laporan; pembelian punya kolom tanggal jatuh tempo opsional (tanpa pengingat).

## 3. Belum terbukti

Lihat `docs/final-test-checklist.md` butir 24 sampai 27 (ditambahkan di patch 4.0).
