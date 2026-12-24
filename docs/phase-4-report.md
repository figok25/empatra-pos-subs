# Laporan Phase 4: Inventory & Transactions

Dokumen hidup, diperbarui di tiap patch. Bila ada konflik, bagian "Keputusan" di sini mengalahkan `docs/phase-4-proposal.md` dan
blueprint v1. Phase 3 sudah di `main` (commit `735617f` dan `ee48508`); Phase 4 dibuka 19 Desember 2026. Keadaan terakhir: patch 4.0 sampai 4.2 selesai dan ada di `main` (`055269b`), 304 test lulus di sandbox dan di Windows pemilik, 33 migrasi.

## 1. Patch

| Patch | Isi | Test | Status |
|---|---|---|---|
| 4.0 | Menu admin dikelompokkan (Dashboard, Master, Transaksi, Sistem; lipat di layar sempit); tombol "Lihat paket" pada halaman 403 fitur paket (admin tenant), "Hubungi admin usaha Anda" untuk kasir; peran pengguna dibagikan sebagai prop Inertia `role` | 287 lulus (tanpa test baru; satu test diperluas) | Selesai: diuji pemilik, di `main` |
| 4.1 | Ledger stok: `stocks`, `stock_movements` (tambah-saja), `post_stock_changes` (kunci berurut), halaman Stok (baca saja), gudang berstok tidak bisa dinonaktifkan, pencabutan `UPDATE`/`DELETE` runtime (D96) | 9 test baru; skrip staging A3 sampai A17 dan B13 sampai B22 diperluas; `docs/concurrency-checks.sh` | Selesai: diuji pemilik, di `main` |
| 4.2 | Penyesuaian stok (dokumen `ADJ-<tahun>-<6 digit>`, enam alasan, daftar item bertanda, langsung final, tambah-saja) dan nomor dokumen lewat `tenant_counters` per jenis dan tahun WIB; halaman daftar, form dengan pencarian produk, dan rincian | 9 test baru; skrip staging A3 sampai A17 dan B13 sampai B22 diperluas; `docs/concurrency-checks.sh` C5 | Selesai: diuji pemilik, di `main` |
| 4.3 | Pengeluaran: `expense_categories` dan `expenses` (dokumen `EXP-<tahun>-<6 digit>`, final langsung), kategori pengeluaran (daftar, tambah, ubah, nonaktifkan), daftar, form, dan rincian pengeluaran, menu Transaksi | 7 test baru (311 lulus di sandbox, 35 migrasi); skrip staging A3 sampai A6 dan A17 diperbarui | Menunggu uji pemilik |
| 4.4 | Pembelian (tanpa pembayaran): `purchases` dan `purchase_items`, draf yang boleh diubah dan dihapus, penerimaan barang yang menambah stok (`PUR-<tahun>-<6 digit>`), daftar, form, rincian, menu Transaksi | 9 test baru; skrip staging A3 sampai A6 dan A17 diperbarui | Menunggu uji pemilik |
| 4.4b | Pembayaran pembelian: `purchase_payments` (dicatat untuk pembelian diterima, tanpa kelebihan bayar, dibatalkan satu per satu dengan alasan), status bayar dan sisa tagihan dihitung, kolom bayar dan total hutang di daftar pembelian | 6 test baru; skrip staging A3 sampai A6 dan A17 diperbarui | Menunggu uji pemilik |
| 4.5 | Penjualan inti, tanpa layar: `sales`, `sale_items`, `sale_payments`, finalisasi atomik lewat `POST /kasir/sales` (JSON), kunci idempotensi, penguncian SKU dan satuan produk | 8 test baru; C6 pada `concurrency-checks.sh` dijalankan di PostgreSQL lokal; skrip staging A3 sampai A6 dan A17 diperbarui | Menunggu uji pemilik (tanpa uji browser) |
| 4.6 | Layar kasir (`/kasir`): pencarian produk dan member (`GET /kasir/products`, `GET /kasir/members`), keranjang, pembayaran dan kembalian, penjualan lewat `POST /kasir/sales`; tanpa struk | 4 test baru (pencarian); fungsi hitung uang diuji dengan Node; pengukuran 50.000 produk; antarmuka belum diuji otomatis | Menunggu uji browser pemilik |
| 4.6b | Struk: halaman cetak 58 dan 80 mm (`GET /kasir/sales/{id}/receipt`), tombol Cetak struk setelah penjualan, dan `receipt_footer` pada outlet (migrasi dan form outlet) | 3 test baru; angka A8 menjadi 42 | Menunggu uji browser dan printer pemilik |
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

- **D103** (4.3) Cara bayar: satu daftar tetap `cash`, `transfer`, `qris`, `other` (Tunai, Transfer bank, QRIS, Lainnya; kartu masuk Lainnya),
  disimpan sebagai teks dengan `CHECK`, dipakai bersama oleh pengeluaran, pembelian (4.4), dan penjualan (4.5) lewat `PAYMENT_METHODS`.
- **D104** (4.3) Outlet pengeluaran boleh kosong (biaya pusat, tampil "Pusat"); bila terisi harus outlet aktif milik tenant (kunci gabungan).
- **D105** (4.3) Pengeluaran langsung final, tanpa draf. Tanggal diisi admin, bawaan hari ini (WIB), boleh mundur, tidak boleh melewati
  hari ini di WIB. Keterangan wajib (maks. 255), jumlah lebih dari nol dengan dua desimal. Tidak ada rute ubah atau hapus; keabadian
  dijaga aplikasi saja, tanpa trigger (daftar uji akhir no. 29).
- **D106** (4.3) Kategori pengeluaran mengikuti pola kategori produk: nama wajib dan unik tanpa membedakan huruf, kode opsional dan unik,
  aktif atau nonaktif, tanpa kategori bawaan. Kategori nonaktif tidak muncul di form baru, tetapi pengeluaran lamanya tetap terbaca.
- **D107** (4.3) Admin tenant saja (`Needs::Operations`), tanpa fitur paket khusus. Kolom void (`voided_at`, alasan, dan sebagainya)
  ditambahkan di 4.7.

- **D108** (4.4) Pembelian dipecah: 4.4 mencakup draf, ubah dan hapus draf, serta penerimaan; 4.4b mencakup pembayaran, status bayar, dan saldo hutang. Void pembelian tetap di 4.7 (D92).
- **D109** (4.4) Status `draft`, `received`, `voided`. Draf tanpa nomor, boleh diubah dan dihapus fisik (dengan audit); nomor `PUR-` diberikan saat diterima, sehingga draf yang dihapus tidak meninggalkan lubang nomor. Setelah diterima, tidak ada ubah atau hapus.
- **D110** (4.4) Isi: supplier aktif, gudang penerima aktif, tanggal pembelian (bawaan hari ini WIB, tidak di masa depan), jatuh tempo opsional (tidak sebelum tanggal pembelian), catatan opsional (maks. 500), 1 sampai 100 baris, produk aktif tanpa kembar, jumlah lebih dari nol (3 desimal, maks. 1.000.000), harga beli lebih dari nol (2 desimal, maks. 1.000.000.000). Tanpa outlet.
- **D111** (4.4) Total = jumlah subtotal baris, tanpa diskon, pajak, atau biaya tambahan (D99). Tiap baris dibulatkan ke 2 desimal setengah naik, disimpan di `line_total`; total yang melebihi kolom (`numeric(14,2)`) ditolak.
- **D112** (4.4) Penerimaan tidak mengubah `products.buy_price`. Alasan: metode valuasi persediaan belum dipilih (Phase 5); daftar uji akhir no. 33.
- **D113** (4.4) Penerimaan satu transaksi: kunci baris pembelian, `post_stock_changes` jenis `Purchase` (kunci gudang dan stok berurutan, D86), lalu nomor dokumen paling akhir. Urutan kunci: pembelian, gudang dan stok, nomor. Void (4.7) harus memakai urutan yang sama.
- **D114** (4.4) Admin tenant saja (`Needs::Operations`); tabel biasa ber-RLS, bukan tambah-saja; keabadian setelah diterima dijaga aplikasi (butir 29).

- **D115** (4.4b) Pembayaran pembelian hanya untuk pembelian berstatus `received`. Jumlah lebih dari nol, dua desimal, dan tidak boleh melebihi sisa tagihan (total dikurangi pembayaran aktif); tanggal bayar tidak di masa depan (WIB) dan tidak sebelum tanggal pembelian; cara bayar dari `PAYMENT_METHODS`; catatan opsional (maks. 255). Pembayaran tidak punya nomor dan tidak bisa diubah.
- **D116** (4.4b) Status bayar (`unpaid`, `partially_paid`, `paid`) dan sisa tagihan dihitung dari pembayaran aktif, tidak disimpan. Saldo hutang sederhana per pembelian = total dikurangi dibayar; total hutang tenant = jumlah sisa semua pembelian diterima. Hutang per supplier, umur hutang, dan jurnal tetap Phase 5. Pembelian diterima yang jatuh temponya sudah lewat (WIB) dan masih bersisa diberi label "Lewat jatuh tempo" (hanya tampilan).
- **D117** (4.4b) Pembayaran yang salah dibatalkan satu per satu: admin tenant, alasan wajib (maks. 255), siapa dan kapan dicatat, dan tidak dihitung lagi; baris tetap tersimpan. `cancel_purchase_payment` dipakai ulang oleh void pembelian di 4.7 (D92).
- **D118** (4.4b) Pencatatan dan pembatalan mengunci baris pembelian lebih dulu (urutan kunci D113), lalu menjumlahkan pembayaran di dalam kunci itu. Audit `purchase.payment_recorded` dan `purchase.payment_cancelled`. Admin tenant saja; kas atau bank asal uang tetap ditunda (D93).

- **D119** (4.5) Tabel `sales` (nomor `SAL-<tahun>-<6 digit>`, outlet, gudang sumber, member opsional, kasir, total, status `completed` atau `voided`, kunci idempotensi), `sale_items` (salinan SKU, nama, satuan, jumlah, harga satuan, jumlah harga baris), dan `sale_payments` (satu baris per penjualan). Tabel biasa ber-RLS: status berubah saat void (4.7).
- **D120** (4.5) Finalisasi atomik dalam satu transaksi: stok dikurangi lewat buku besar (jenis `Sale`), dokumen, item, pembayaran, dan audit disimpan bersama. Satu baris yang kekurangan stok menggagalkan seluruh penjualan; stok negatif ditolak. Penjualan tidak punya draf.
- **D121** (4.5) Harga selalu dari server: klien hanya mengirim produk dan jumlah; harga jual produk saat itu disimpan sebagai salinan. Produk berharga jual 0 ditolak. Tanpa diskon, pajak, dan biaya tambahan (D99); jumlah harga baris dibulatkan setengah naik (D111); total harus lebih dari nol.
- **D122** (4.5) Kunci idempotensi 16 sampai 64 karakter (huruf, angka, `-`, `_`), unik per tenant. Pengiriman ulang oleh pengguna yang sama mengembalikan penjualan yang sama (`replayed: true`) tanpa mengurangi stok lagi; pengguna lain dengan kunci itu ditolak (409). Dua permintaan serentak dengan kunci sama bergantian lewat kunci penasihat transaksi (`pg_advisory_xact_lock`), dibuktikan di C6.
- **D123** (4.5) Gudang sumber = gudang default outlet. Admin boleh menjual di semua outlet aktif; kasir hanya di outlet yang ditugaskan (403 di luar itu). Outlet tidak aktif atau tanpa gudang default aktif ditolak.
- **D124** (4.5) Isi penjualan: 1 sampai 100 baris, produk aktif tanpa kembar, jumlah > 0 (3 desimal, maks. 1.000.000), member opsional dan aktif (tanpa poin).
- **D125** (4.5) Pembayaran lunas saat transaksi, tanpa piutang. Cara bayar dari `PAYMENT_METHODS`. Untuk tunai, klien boleh mengirim uang diterima (tidak kurang dari total); kembalian dihitung dan disimpan, dan database menolak uang diterima untuk cara bayar selain tunai.
- **D126** (4.5) Urutan kunci: kunci idempotensi, gudang dan stok menurut id, lalu nomor dokumen paling akhir. Id penjualan dipesan lebih dulu dari urutan tabel agar setiap mutasi stok bisa menunjuk dokumennya, sedangkan nomor (yang mengunci penghitung) diambil sesudah kunci stok.
- **D127** (4.5) SKU dan satuan produk terkunci begitu produk muncul di pembelian (termasuk draf), penjualan, penyesuaian stok, atau mutasi stok (butir 14, D95). Nama, kategori, dan harga tetap bisa diubah karena penjualan menyimpan salinannya.
- **D128** (4.5) Admin dan kasir menjual lewat `POST /kasir/sales` (JSON) di grup `Needs::Operations`. Belum ada halaman: layar kasir di 4.6, daftar dan void di 4.7 (D101).

- **D129** (4.6) `/kasir` menjadi layar kasir (React, tata letak untuk ponsel dan layar lebar), untuk kasir dan admin. Outlet dipilih otomatis bila hanya satu yang boleh dipakai; pilihan terakhir diingat di perangkat; mengganti outlet mengosongkan keranjang (dengan konfirmasi).
- **D130** (4.6) Pencarian produk `GET /kasir/products?outlet_id=&q=`: nama, SKU, atau barcode (tanpa membedakan huruf), maksimal 20 hasil urut nama, hanya produk aktif berharga jual > 0, dengan saldo di gudang default outlet itu (informasi; server tetap memutuskan). Outlet diperiksa dengan `sellable_outlet`, aturan yang sama dengan penjualan. `exact` memuat id produk yang barcodenya sama persis dengan teks; Enter pada hasil `exact` (atau pada satu-satunya hasil) langsung memasukkannya ke keranjang.
- **D131** (4.6) Keranjang disimpan di `sessionStorage` (tahan muat ulang, hilang saat tab ditutup). Produk yang sama digabung (jumlah bertambah satu), jumlah boleh 3 desimal, peringatan bila melebihi saldo yang terlihat. Harga tidak bisa diubah kasir. Jumlah baris dan total dihitung dengan `BigInt` dan pembulatan setengah naik yang sama dengan server.
- **D132** (4.6) Member opsional, dicari lewat `GET /kasir/members?q=` (kode, nama, atau telepon; aktif saja; maksimal 20); bawaannya tanpa member.
- **D133** (4.6) Pembayaran: empat cara bayar. Tunai punya kolom uang diterima (boleh kosong), tombol cepat (uang pas, 20rb, 50rb, 100rb), dan kembalian langsung; tombol Bayar nonaktif bila uang diterima kurang dari total atau jumlah baris tidak valid.
- **D134** (4.6) Kunci idempotensi dibuat di klien saat Bayar ditekan dan **dibuang setiap kali isi keranjang, member, cara bayar, uang diterima, atau outlet berubah**. Setelah koneksi putus atau galat server, kunci yang sama dipakai lagi oleh tombol "Coba lagi" (bila penjualan ternyata sudah masuk, server mengembalikan yang lama dan tidak mengurangi stok lagi). Setelah penolakan (4xx) kunci dibuang. Alasan aturan perubahan: server mengembalikan penjualan lama untuk kunci yang sama tanpa memeriksa isinya (butir 46).
- **D135** (4.6) Setelah berhasil: ringkasan (nomor, total, cara bayar, uang diterima, kembalian, dan tanda bila ini pengiriman ulang), lalu "Transaksi baru". Tombol cetak struk menyusul di 4.6b. Sesi yang berakhir (jawaban berupa pengalihan ke halaman login) menampilkan pesan, bukan layar kosong.
- **D136** (4.6) Pencarian tidak memerlukan indeks trigram: dengan 50.000 produk satu tenant (dan 20.000 milik tenant lain) di PostgreSQL 17 sandbox, pencarian `ilike` pada nama, SKU, dan barcode berurutan nama dengan `limit 20` memerlukan 13 sampai 31 ms (terburuk: satu huruf yang cocok dengan hampir semua baris), menghitung baris pencarian 13 sampai 14 ms, dan halaman produk ke-1000 (`offset 25000`) 53 ms. Batas yang disepakati 100 ms.
- **D137** (4.6b) Struk berupa halaman HTML gaya cetak untuk 58 mm (bawaan) dan 80 mm (pilihan yang diingat per perangkat), `receipt_footer` pada outlet (D100), dan kasir hanya boleh membuka struk penjualannya sendiri (D101).

- **D138** (4.6b) Struk dibuka di tab baru lewat tombol "Cetak struk" pada ringkasan penjualan. Isinya: nama usaha; outlet dengan alamat dan telepon bila ada; nomor; tanggal dan jam WIB; kasir; member; baris (nama, jumlah, satuan, harga satuan, jumlah harga) dari salinan penjualan; total; cara bayar; uang diterima dan kembalian; teks bawah struk. Lebar 58 mm (bawaan) atau 80 mm, pilihan diingat per perangkat. Penjualan yang dibatalkan ditandai "DIBATALKAN". Kasir hanya bisa membuka struk penjualannya sendiri (403 untuk milik orang lain); admin membuka semua struk tenant. Nama, alamat, telepon, dan teks bawah struk outlet dibaca saat struk dibuka, bukan salinan penjualan (butir 48).
- **D139** (4.6b) `outlets.receipt_footer` (`varchar(255)`, boleh kosong), diisi di form outlet dengan batas 255 karakter.

## 3. Temuan patch 4.1

- **Test dua koneksi tidak mungkin di test Rust.** Tiap test berjalan dalam transaksi yang tidak pernah di-commit (`docs/testing.md` crate), jadi koneksi kedua tidak melihat datanya. Proposal menyebut "test dua koneksi"; yang dibuat gantinya adalah `docs/concurrency-checks.sh`, dua sesi `psql` sungguhan pada tabel yang sama. Hasil di sandbox (PostgreSQL 17, role sungguhan): sesi kedua menunggu 1,5 detik dan melihat stok nol, `CHECK` menolak pengurangan nekat, dua dokumen berurutan terbalik selesai tanpa deadlock, kontrol berurutan terbalik memang deadlock, dan penonaktifan gudang menunggu pengiriman stok yang sedang berjalan. Ini membuktikan **pola kunci di database**, bukan aksi Rust itu sendiri; aksi Rust diuji untuk logika dan atomisitas dalam satu koneksi. Butir 28 daftar uji akhir mencatat sisanya.
- **Urutan kunci tetap:** gudang (bersama, menurut id), lalu baris `stocks` (menurut gudang dan produk), lalu nomor dokumen. Penonaktifan gudang mengambil kunci eksklusif pada baris gudang sebelum membaca saldo.
- **D96 terbukti dengan role sungguhan:** migrasi dijalankan sebagai `empatra_owner` dengan default privileges produksi; `empatra_runtime` hanya punya `INSERT, SELECT` pada `product_price_changes` dan `stock_movements`. Di database lokal tanpa role itu, `REVOKE` dilewati.
- **`stocks` dibuat saat mutasi pertama** (upsert `ON CONFLICT DO NOTHING`, lalu `FOR UPDATE`); tanpa baris berarti nol. Halaman Stok hanya menampilkan pasangan yang pernah bergerak.

## 3a. Temuan patch 4.2

- **Id dokumen dipesan dari sequence sebelum stok diposting.** Mutasi harus menunjuk dokumennya (`document_id`), sedangkan nomor dokumen harus diambil paling akhir (D88, urutan kunci tetap). Jalan keluarnya: `nextval` sequence tabel dokumen di awal, stok diposting dengan id itu, nomor diambil setelahnya, lalu dokumen disimpan dengan id yang dipesan. Id yang terbuang saat transaksi batal tidak masalah; nomor tidak pernah berlubang (terbukti di test dan di `concurrency-checks.sh` C5). Pola yang sama dipakai penjualan dan pembelian di patch berikutnya.
- **Tahun nomor menurut WIB:** `laravel::now().in_tz("Asia/Jakarta")`; test memajukan jam ke 31 Desember 16:59 UTC (masih 2026) dan 17:00 UTC (sudah 2027, penghitung mulai lagi dari 1).
- **Pencarian produk di form** memakai muat ulang parsial Inertia (`only: ['matches']`), bukan endpoint JSON: tidak ada rute baru dan hak akses tetap dijaga oleh halaman yang sama.
- **Item bertanda:** form menerima selisih (positif menambah, negatif mengurangi), bukan "jumlah hasil hitung". Bila pemilik lebih suka mengisi hasil hitung dan membiarkan sistem menghitung selisih, itu perubahan di form saja.
- **Tidak ada void atau ubah** untuk penyesuaian: koreksi lewat penyesuaian baru (keputusan D87).

## 3b. Temuan patch 4.3

- **Kunci gabungan dengan kolom boleh kosong:** `expenses.outlet_id` boleh `NULL`; kunci asing gabungan `(tenant_id, outlet_id)` tidak diperiksa bila salah satu kolomnya kosong, jadi biaya pusat lolos, dan outlet tenant lain tetap ditolak (terbukti di test database).
- **Tanggal dihitung di WIB, bukan UTC:** pemeriksaan "tidak di masa depan" memakai tanggal Jakarta (`laravel::now().in_tz("Asia/Jakarta")`); test memajukan jam ke 17:30 UTC, saat Jakarta sudah tanggal berikutnya.
- **Jumlah yang diketik dengan titik ribuan:** "150.000" terbaca 150 oleh `Decimal`. Form memberi petunjuk dan menampilkan "Terbaca: Rp 150" agar salah ketik terlihat sebelum disimpan; bentuk masukan rupiah yang lebih ramah dicatat di daftar uji akhir no. 32.
- **Skrip staging pemilik** (A3, A4, A5, A6, A17) diperbarui dan angkanya dicocokkan dengan database lokal yang dimigrasi penuh (17 tabel ber-RLS, 19 kebijakan, 12 tabel hak penuh, 15 kunci gabungan); belum dijalankan di staging pemilik.

## 3c. Temuan patch 4.4

- **`Decimal::round` setengah-genap, `with_scale` memotong:** keduanya bukan pembulatan setengah-naik yang disepakati (D111). Pembulatan ditulis sendiri (`round_money`: potong, lalu tambah satu sen bila sisanya setengah sen atau lebih) dan dikunci test: 0,5 x 0,01 menjadi 0,01 dan 1,5 x 0,01 menjadi 0,02. Test gagal bila pembulatan dimatikan.
- **Nomor `NULL` pada kolom unik:** `purchases.number` kosong selama draf; PostgreSQL menganggap `NULL` tidak sama satu sama lain, jadi banyak draf boleh ada, sedangkan dua pembelian bernomor sama dalam satu tenant ditolak (terbukti di test database). `CHECK` menjaga draf selalu tanpa nomor dan status lain selalu bernomor.
- **Penerimaan yang ditolak tidak memakai nomor:** produk atau gudang yang dinonaktifkan sesudah draf dibuat membuat penerimaan ditolak seluruhnya (tidak ada stok yang masuk sebagian) dan nomor berikutnya tetap `...000001`.
- **Skrip staging pemilik** (A3 sampai A6, A17) diperbarui lagi dan dicocokkan di database lokal: 19 tabel ber-RLS, 21 kebijakan, 14 tabel hak penuh, 19 kunci gabungan; belum dijalankan di staging pemilik.

## 3d. Temuan patch 4.4b

- **Kunci baris pembelian menjaga batas bayar:** jumlah yang sudah dibayar dihitung di dalam kunci, jadi dua pembayaran serentak tidak bisa bersama-sama melewati sisa tagihan. Dengan satu koneksi test hanya membuktikan logika batasnya (bayar tepat sisa lolos, lebih satu sen ditolak); kondisi balapan ada di butir 37.
- **Pembayaran dibatalkan tidak dihitung:** satu-satunya penyaring di `paid_by_purchase` adalah status `active`; test gagal bila penyaring itu dihapus, begitu juga bila batas kelebihan bayar dihapus.
- **Nama label bentrok:** `paymentStatusLabel` sudah dipakai untuk pembayaran platform; label pembelian diberi nama `purchasePaymentStatusLabel`.
- **Skrip staging pemilik** diperbarui lagi dan dicocokkan di database lokal: 20 tabel ber-RLS, 22 kebijakan, 15 tabel hak penuh, 20 kunci gabungan; belum dijalankan di staging pemilik.

## 3e. Temuan patch 4.5

- **Id dipesan sebelum nomor:** mutasi stok perlu `document_id`, tetapi nomor tidak boleh diambil sebelum kunci stok (dua penjualan bisa saling menunggu: satu memegang penghitung dan menunggu stok, satu memegang stok dan menunggu penghitung). Karena itu id diambil dari `nextval(pg_get_serial_sequence('sales','id'))`, stok diposting, lalu nomor diambil dan baris disimpan dengan id itu. Bila transaksi gagal, id hangus (lubang pada id, bukan pada nomor).
- **Kunci penasihat untuk kunci idempotensi:** tanpanya dua permintaan serentak sama-sama tidak menemukan penjualan lama, lalu yang kedua gagal di indeks unik (500). C6b menunjukkan perilaku tanpa kunci (sesi B melihat 0, lalu INSERT-nya gagal dengan `sales_tenant_id_idempotency_key_unique`); C6 menunjukkan perilaku dengan kunci (sesi B menunggu, lalu melihat 1).
- **Penjualan gagal tidak memakai nomor:** satu baris kekurangan stok mengembalikan seluruh transaksi; penjualan berikutnya mendapat `...000001`.
- **Penguncian SKU mencakup draf pembelian:** produk di `purchase_items` (bahkan draf) tidak bisa berganti SKU atau satuan; cabang `sale_items` pada pemeriksaan praktis tumpang tindih dengan mutasi stok, karena setiap penjualan membuat mutasi.
- **Skrip staging pemilik** diperbarui lagi dan dicocokkan di database lokal: 23 tabel ber-RLS, 25 kebijakan, 18 tabel hak penuh, 26 kunci gabungan; belum dijalankan di staging pemilik.

## 3f. Temuan patch 4.6

- **Fetch dari halaman memenuhi CSRF tanpa token:** `PreventRequestForgery` meloloskan permintaan yang membawa `Sec-Fetch-Site: same-origin`, yang dikirim browser sendiri; token dari cookie `XSRF-TOKEN` tetap dikirim sebagai cadangan di `lib/cashierApi.ts`.
- **Sesi yang berakhir menjawab pengalihan HTML, bukan JSON:** permintaan tamu ke `/kasir/products` dijawab 302 ke `/login` (test memastikannya), jadi klien mengenali `response.redirected` atau jawaban non-JSON sebagai sesi berakhir.
- **Pemeriksaan outlet dipakai ulang:** `sellable_outlet` dipisahkan dari `create_sale`; pencarian stok dan penjualan memakai aturan yang sama (aktif, ditugaskan, gudang default aktif).
- **Pengukuran dilakukan di sandbox:** satu mesin, PostgreSQL 17, data acak berbentuk md5; bukan perangkat keras atau data nyata pemilik (butir 15 tetap menyarankan pengukuran ulang di staging).
- **Hasil uji pemilik patch 4.5** dicatat di `docs/staging-results-2026-12-22.md`; teks harapan A6, A8, dan A16 pada `staging-checks-owner.sql` dan kepala `concurrency-checks.sh` diperbaiki.

## 3g. Temuan patch 4.6b

- **Cetak lewat CSS, bukan perpustakaan:** halaman struk memasang `@page { size: 58mm auto }` (atau 80 mm) dan menyembunyikan semua selain `#receipt` saat dicetak; kontrol di layar memakai varian `print:hidden`. Lebar bidang cetak 48 mm untuk kertas 58 mm dan 72 mm untuk 80 mm, ukuran yang lazim pada printer termal, dan belum dicoba pada printer mana pun (butir 47).
- **Akses struk memakai `Option`:** `(admin atau pembuat penjualan).then_some(()).or_abort(403)` mengubah aturan menjadi satu rantai; penjualan milik tenant lain 404 karena RLS, dan id yang tidak ada juga 404.
- **Kolom baru tidak perlu hak baru:** `empatra_app` memegang hak tingkat tabel pada `outlets`, jadi `alter table outlets add column` cukup; skrip staging tidak berubah kecuali A8 (42 migrasi).
- **Struk hanya terjangkau dari ringkasan penjualan** sampai daftar penjualan ada di 4.7.

## 4. Belum terbukti

Lihat `docs/final-test-checklist.md` butir 24 sampai 27 (ditambahkan di patch 4.0) dan butir 29 sampai 32 (patch 4.3) butir 33 sampai 36 (patch 4.4), dan butir 37 sampai 39 (patch 4.4b), butir 40 sampai 43 (patch 4.5), dan butir 44 sampai 46 (patch 4.6), dan butir 47 sampai 48 (patch 4.6b).

## 5. Serah-terima ke sesi berikutnya (19 Desember 2026)

### Keadaan
- `main` di `055269b` ("Stock adjustments and document numbers"). Patch 4.0, 4.1, dan 4.2 sudah diuji pemilik di browser dan Windows.
- 15 tabel tenant ber-RLS (13 sebelumnya ditambah `stocks`, `stock_movements`, `stock_adjustments`, `stock_adjustment_items`) dan `audit_logs`;
  tambah-saja: `product_price_changes`, `stock_movements`, `stock_adjustments`, `stock_adjustment_items` (D96).
- Bahan yang bisa dipakai ulang: `post_stock_changes` (`src/actions/stock_ledger.rs`), `next_document_number` dan enum `Document`
  (`src/actions/numbered_code.rs`; tambah varian per jenis dokumen: `Purchase` = `PUR`, `Sale` = `SAL`, `Expense` = `EXP`),
  pola "pesan id dari sequence, posting stok, ambil nomor, simpan dokumen" (`src/actions/stock_adjustments.rs`), pencarian produk
  lewat muat ulang parsial Inertia (`resources/js/pages/admin/stock-adjustments/Create.tsx`), `formatQuantity`, `formatDateTime`,
  `stockReasonLabel` di `resources/js/lib/labels.ts`.

### Rencana rinci patch 4.3 sampai 4.8 (keputusan sudah ada di bagian 2)
- **4.3 Pengeluaran** (D93): `expense_categories` (per tenant, kode unik tanpa membedakan huruf, aktif atau nonaktif) dan `expenses`
  (nomor `EXP-`, outlet, kategori, jumlah `numeric(14,2)`, tanggal menurut WIB, metode bayar, catatan, status `final` atau `voided`;
  tabel biasa ber-RLS, bukan tambah-saja, karena status berubah saat void, tetapi jumlah dan kategori tidak boleh diubah setelah final).
  Final langsung; koreksi lewat void (patch 4.7). Admin tenant saja. Kategori: daftar, tambah, ubah, nonaktifkan, mengikuti pola kategori produk.
- **4.4 Pembelian** (D89, D92, D102): `purchases` (draft, received, voided; nomor `PUR-` diberikan saat diterima, bukan saat draf; supplier,
  gudang, tanggal jatuh tempo opsional), `purchase_items` (harga beli dan jumlah), `purchase_payments`. Menerima barang memanggil
  `post_stock_changes` jenis `Purchase`; status bayar dihitung dari pembayaran. Harga beli terakhir produk tidak berubah otomatis
  (putuskan dengan pemilik bila diinginkan). Retur ditunda.
- **4.5 Penjualan, inti tanpa layar** (D90, D91, D99, D101): `sales`, `sale_items` (snapshot nama, SKU, harga, satuan), `sale_payments`
  (satu baris per transaksi untuk sekarang), kunci idempotensi unik `(tenant_id, kunci)`, nomor `SAL-`. Gudang sumber = gudang default
  outlet. Urutan kunci: gudang, stok (menurut id), nomor dokumen. Total = subtotal (tanpa diskon, pajak, biaya tambahan). Admin dan
  kasir menjual; kasir hanya di outlet yang ditugaskan. Dua `curl` paralel untuk stok terakhir membuktikan butir 28 daftar uji akhir.
- **4.6 Layar kasir dan struk** (D94, D97, D100): pencarian nama, SKU, barcode; keranjang; member; metode bayar; kembalian; kolom
  `receipt_footer` pada outlet; struk HTML 58 dan 80 mm, cetak dari browser. Ukur pencarian dengan 50.000 produk (butir 15).
- **4.7 Riwayat dan void** (D92, D101): daftar dan rincian penjualan, pembelian, pengeluaran; void hanya admin tenant dengan alasan wajib;
  void penjualan dan pembelian memanggil `post_stock_changes` jenis `Void` dan menolak bila saldo akan negatif; pembayaran dibatalkan.
  Kasir melihat transaksinya sendiri.
- **4.8 Penutup:** laporan Phase 4 final, runbook staging, hasil staging, usulan Phase 5 (laporan dan ekspor, pajak dan diskon, akuntansi,
  job tenant, rekening supplier), perbarui `AGENTS.md`.

### Hal yang perlu diputuskan pemilik (tanyakan di sesi yang bersangkutan, jangan menebak)
- 4.4: apakah menerima pembelian memperbarui harga beli produk; apakah draf pembelian bisa diubah dan dihapus (rekomendasi: ya, hanya selama draf).
- 4.5 dan 4.6: metode bayar penjualan; lebar struk bawaan; apakah kasir boleh menjual dengan harga selain harga jual produk (rekomendasi: tidak).
- Pajak (butir 24): per produk atau per tenant, harga termasuk pajak atau belum; dibahas sebelum Phase 5, bukan di Phase 4.

### Jebakan baru dari patch 4.0 sampai 4.2 (tambahan di atas daftar di prompt sesi)
- **Test Rust tidak bisa memakai dua koneksi:** tiap test berjalan dalam transaksi yang tidak pernah di-commit. Bukti kunci ada di
  `docs/concurrency-checks.sh` (dua sesi `psql`); tambahkan pemeriksaan baru ke sana, dan buktikan jalur Rust dengan permintaan paralel
  nyata di staging (butir 28).
- **`db::query!` tidak mendukung `{x:raw}`**; tulis tiap pernyataan SQL secara literal. Satu pernyataan yang ditolak membuat transaksi
  `within_tenant` gagal: di test, taruh tiap pernyataan yang diharapkan gagal di `within_tenant_of` sendiri-sendiri.
- **`create!` menerima `id` eksplisit** (dipakai untuk id yang dipesan dari sequence); `Stock::query()...first()` mengembalikan `Option`.
- **`secure_append_only` kini ikut mencabut `UPDATE` dan `DELETE` dari `empatra_runtime`** bila role itu ada; tabel tambah-saja baru
  tidak perlu langkah tambahan. Tabel dengan kolom status yang berubah (pengeluaran, penjualan, pembelian) memakai `secure` biasa.
- **Menu admin** didefinisikan di `resources/js/layouts/adminMenu.ts`; halaman galat membaca prop bersama `role`.
- **Perintah Windows:** migrasi dengan `cargo run -- migrate`, bukan `php artisan migrate`.
- **Sandbox:** PostgreSQL berhenti di antara perintah dan disk cepat penuh; ikuti catatan di prompt sesi. Skrip staging dijalankan dengan
  migrasi langsung sebagai `empatra_owner` ke `empatra_staging` (lebih setia daripada `pg_dump`), `PGPASSWORD=o`/`r` untuk owner dan runtime.
