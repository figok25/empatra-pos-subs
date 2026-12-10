# Empatra POS --- Product & Technical Blueprint

**Dokumen:** Blueprint Produk dan Teknis\
**Versi:** 1.0\
**Status:** Draft awal sebelum pengembangan\
**Pemilik produk:** Empatra DigiTech\
**Platform:** Web-based POS SaaS\
**Backend target:** Laravel Rust\
**Frontend target:** Inertia + React atau Vue\
**Database:** PostgreSQL\
**Model bisnis:** SaaS berlangganan dengan manual billing

------------------------------------------------------------------------

## 1. Ringkasan Produk

Empatra POS adalah aplikasi Point of Sale (POS) berbasis web yang
ditujukan untuk membantu perusahaan mengelola outlet, produk,
persediaan, supplier, member, pengeluaran, pembelian, penjualan,
pengguna, dan laporan keuangan operasional.

Produk dibangun sebagai **Software as a Service (SaaS) multi-tenant**.
Satu tenant mewakili satu perusahaan dan dapat memiliki banyak outlet
serta gudang. Setiap perusahaan memiliki data yang terisolasi dari
perusahaan lain.

Aplikasi memiliki dua area operasional utama:

1.  **Admin Panel** --- akses penuh untuk mengelola perusahaan dan
    seluruh operasional POS.
2.  **Kasir Panel** --- akses terbatas untuk melakukan transaksi
    penjualan melalui outlet yang ditugaskan.

Di luar area tenant, terdapat **Super Admin Platform** milik Empatra
DigiTech untuk mengelola tenant, paket, masa trial, subscription,
invoice langganan, dan verifikasi pembayaran.

### 1.1 Tujuan Produk

-   Menyediakan POS yang mudah digunakan untuk bisnis retail dan usaha
    dagang.
-   Memusatkan pengelolaan banyak outlet dalam satu akun perusahaan.
-   Mengontrol stok barang berdasarkan outlet dan gudang.
-   Mencatat pembelian, penjualan, pengeluaran, serta arus kas
    operasional.
-   Menyediakan laporan yang membantu pemilik usaha memahami kinerja
    bisnis.
-   Menawarkan sistem melalui skema berlangganan.
-   Menjaga data setiap perusahaan tetap terpisah.

### 1.2 Prinsip Produk

-   Admin memiliki kendali penuh atas operasional tenant.
-   Kasir hanya dapat mengakses fungsi penjualan yang diberikan.
-   Semua perubahan stok harus memiliki riwayat pergerakan.
-   Transaksi yang sudah difinalisasi tidak boleh diubah atau dihapus
    sembarangan.
-   Perhitungan laporan harus dapat ditelusuri ke transaksi sumber.
-   Data tenant tidak boleh dapat diakses tenant lain.
-   Data bisnis tetap disimpan ketika masa subscription berakhir;
    pembatasan akses tidak berarti penghapusan data.

------------------------------------------------------------------------

## 2. Ruang Lingkup dan Batasan

### 2.1 Termasuk dalam Versi Awal

-   Multi-tenant SaaS.
-   Super Admin platform.
-   Admin dan Kasir pada masing-masing tenant.
-   Multi-outlet dan multi-gudang.
-   Master data.
-   Pengeluaran.
-   Pembelian.
-   Penjualan.
-   Riwayat transaksi.
-   Laporan operasional dan akuntansi dasar.
-   Pengelolaan user kasir.
-   Trial 14 hari yang dapat diberikan Super Admin.
-   Manual billing untuk pembayaran subscription.
-   Audit log dan kontrol akses.

### 2.2 Tidak Menjadi Prioritas MVP

Fitur berikut dapat dipertimbangkan setelah sistem inti stabil:

-   Integrasi payment gateway otomatis.
-   Integrasi QRIS dinamis langsung dari POS.
-   Akuntansi penuh seperti jurnal umum kompleks, neraca saldo, dan
    laporan pajak.
-   Payroll dan HR.
-   Program loyalty dengan poin kompleks.
-   Marketplace atau penjualan online.
-   Aplikasi mobile native.
-   Integrasi perangkat kasir khusus yang belum diuji.
-   Sinkronisasi offline-first.
-   Multi-currency dan multi-company dalam satu tenant.

### 2.3 Asumsi Operasional

-   Versi awal menggunakan satu mata uang utama, yaitu IDR.
-   Zona waktu default `Asia/Jakarta`, dengan konfigurasi tenant jika
    diperlukan.
-   Harga dan nilai uang disimpan sebagai angka desimal atau integer
    satuan terkecil secara konsisten; jangan menggunakan floating point
    untuk kalkulasi uang.
-   Setiap transaksi memiliki nomor dokumen unik dalam lingkup tenant.
-   Satu tenant dapat memiliki banyak outlet dan gudang.
-   Kasir ditugaskan ke outlet tertentu dan tidak otomatis dapat melihat
    data outlet lain.
-   Admin tenant dapat mengakses seluruh outlet dan gudang milik tenant.

------------------------------------------------------------------------

## 3. Jenis Pengguna dan Hak Akses

Sistem memiliki tiga lapisan pengguna: Super Admin platform, Admin
tenant, dan Kasir tenant.

### 3.1 Super Admin Platform

Super Admin adalah pengelola layanan Empatra POS, bukan admin
operasional perusahaan pelanggan.

Tanggung jawab:

-   Melihat daftar tenant.
-   Membuat, mengaktifkan, menangguhkan, dan mengelola tenant.
-   Mengatur paket dan fitur subscription.
-   Memberikan trial kepada tenant.
-   Mengatur durasi trial dan tanggal kedaluwarsa.
-   Melihat status subscription.
-   Membuat atau memantau invoice langganan.
-   Memverifikasi pembayaran manual.
-   Mengelola konfigurasi platform.
-   Melihat audit log platform.
-   Mengelola pengumuman atau informasi layanan.

Akses Super Admin ke data operasional tenant harus dibatasi. Jika
dukungan teknis membutuhkan akses, akses tersebut harus melalui
mekanisme impersonation/support access yang memiliki alasan, batas
waktu, dan audit log.

### 3.2 Admin Tenant

Admin tenant memiliki akses penuh terhadap operasional perusahaan.

Tanggung jawab:

-   Mengelola profil perusahaan.
-   Mengelola outlet dan gudang.
-   Mengelola kategori dan produk.
-   Mengelola stok.
-   Mengelola member dan supplier.
-   Mencatat pengeluaran.
-   Mengelola pembelian.
-   Mengelola penjualan jika diperlukan.
-   Melihat seluruh riwayat transaksi tenant.
-   Melihat laporan.
-   Mengelola user kasir.
-   Mengatur penugasan kasir ke outlet.
-   Mengatur konfigurasi operasional tenant.

Admin dapat melakukan seluruh tindakan operasional, tetapi transaksi
yang sudah final tetap harus mengikuti aturan koreksi, pembatalan,
retur, dan audit trail.

### 3.3 Kasir

Kasir hanya dapat melakukan transaksi penjualan.

Hak akses default:

-   Login.
-   Melihat halaman kasir.
-   Mencari dan memilih produk yang tersedia pada outlet/gudang yang
    ditugaskan.
-   Membuat transaksi penjualan.
-   Memilih member jika fitur member diaktifkan.
-   Mencatat metode pembayaran yang diizinkan.
-   Menyelesaikan transaksi.
-   Melihat atau mencetak struk transaksi miliknya sesuai kebijakan
    tenant.
-   Melihat riwayat transaksi miliknya jika diizinkan Admin.

Kasir tidak boleh:

-   Membuka dashboard Admin.
-   Mengelola outlet, kategori, produk, atau stok.
-   Mengelola member atau supplier.
-   Mencatat pembelian dan pengeluaran.
-   Mengubah harga produk secara bebas.
-   Mengubah transaksi final.
-   Menghapus transaksi.
-   Melihat laporan keuangan.
-   Mengelola user.
-   Mengubah pengaturan perusahaan.

**Prinsip:** antarmuka Kasir dibuat sederhana dan fokus pada kecepatan
transaksi. Semua endpoint backend tetap wajib memvalidasi izin;
menyembunyikan menu saja bukan pengamanan.

### 3.4 Matriks Hak Akses

  Fitur                                 Super Admin   Admin Tenant      Kasir
  ------------------------- ----------------------- -------------- ----------
  Mengelola tenant                               Ya          Tidak      Tidak
  Mengelola paket/trial                          Ya          Tidak      Tidak
  Verifikasi subscription                        Ya          Tidak      Tidak
  Dashboard tenant                 Support terbatas             Ya      Tidak
  Outlet dan gudang                           Tidak             Ya      Tidak
  Kategori dan produk                         Tidak             Ya      Tidak
  Stok dan mutasi                             Tidak             Ya      Tidak
  Member dan supplier                         Tidak             Ya      Tidak
  Pengeluaran                                 Tidak             Ya      Tidak
  Pembelian                                   Tidak             Ya      Tidak
  Penjualan                                   Tidak             Ya         Ya
  History transaksi           Platform billing saja             Ya   Terbatas
  Laporan                             Platform saja             Ya      Tidak
  User kasir                                  Tidak             Ya      Tidak

Implementasi akses per area (Phase 1): `/platform` hanya Super Admin, `/admin` hanya Admin Tenant,
`/kasir` untuk Kasir dan Admin Tenant (Admin boleh menjual sesuai matriks). `/dashboard` hanya mengarahkan
user ke area sesuai role-nya. Super Admin tidak masuk ke area tenant; akses dukungan teknis tetap lewat
mekanisme impersonation (3.1) yang belum dibuat. Aturan ada di `AreaPolicy` (`src/models/user.rs`).

------------------------------------------------------------------------

## 4. Struktur Navigasi Aplikasi Tenant

Admin Panel memiliki sidebar dengan kelompok menu berikut.

### 4.1 Dashboard

-   Ringkasan penjualan hari ini.
-   Total transaksi hari ini.
-   Total pendapatan penjualan.
-   Ringkasan pembelian.
-   Ringkasan pengeluaran.
-   Produk dengan stok menipis.
-   Produk terlaris.
-   Grafik penjualan berdasarkan periode.
-   Performa outlet.
-   Ringkasan pembayaran dan piutang jika fitur piutang diaktifkan.

Dashboard harus mendukung filter periode dan outlet. Angka pada
dashboard harus berasal dari transaksi yang valid dan tidak memasukkan
transaksi draft, dibatalkan, atau void.

### 4.2 Tab Master

#### A. Outlet

Data outlet milik tenant.

Field inti:

-   Kode outlet.
-   Nama outlet.
-   Alamat.
-   Nomor telepon.
-   Penanggung jawab.
-   Status aktif/nonaktif.
-   Gudang default (opsional).

Aturan:

-   Kode outlet unik dalam tenant.
-   Outlet nonaktif tidak dapat dipilih untuk transaksi baru.
-   Outlet yang sudah memiliki transaksi tidak boleh dihapus permanen;
    gunakan status nonaktif.
-   Admin dapat melihat seluruh outlet.
-   Kasir hanya melihat outlet yang ditugaskan.

#### B. Kategori

Field inti:

-   Nama kategori.
-   Kode kategori (opsional).
-   Deskripsi.
-   Status aktif/nonaktif.

Aturan:

-   Kategori dimiliki tenant.
-   Produk dapat memiliki satu kategori utama pada MVP.
-   Kategori yang sudah digunakan produk tidak boleh dihapus permanen.

#### C. Produk / Stok Produk

Master produk:

-   SKU/kode produk.
-   Barcode (opsional).
-   Nama produk.
-   Kategori.
-   Satuan.
-   Deskripsi.
-   Harga beli default.
-   Harga jual.
-   Foto produk (opsional).
-   Status aktif/nonaktif.
-   Pengaturan stok minimum.
-   Pajak produk (opsional, sesuai konfigurasi tenant).

Stok produk:

-   Stok per gudang.
-   Stok tersedia.
-   Stok tertahan/reserved jika kelak diperlukan.
-   Stok minimum.
-   Riwayat mutasi stok.
-   Nilai persediaan sesuai metode valuasi yang ditetapkan.

Aturan:

-   SKU unik dalam tenant.
-   Barcode dapat dibuat unik dalam tenant jika digunakan.
-   Produk tidak boleh langsung mengubah stok melalui form master.
-   Perubahan stok harus melalui pembelian, penjualan, penyesuaian stok,
    retur, atau transfer antar-gudang.
-   Perubahan harga harus memiliki jejak perubahan.
-   Produk yang sudah pernah digunakan dalam transaksi dinonaktifkan,
    bukan dihapus.

#### D. Member

Field inti:

-   Kode member.
-   Nama.
-   Nomor telepon.
-   Email (opsional).
-   Alamat (opsional).
-   Tanggal bergabung.
-   Status.
-   Catatan.

Fitur:

-   Pencarian member ketika transaksi.
-   Riwayat pembelian member.
-   Total belanja.
-   Informasi transaksi terakhir.

Program poin/loyalty tidak termasuk MVP kecuali diputuskan kemudian.

#### E. Supplier

Field inti:

-   Kode supplier.
-   Nama supplier.
-   Kontak person.
-   Nomor telepon.
-   Email.
-   Alamat.
-   Informasi rekening (opsional dan harus dilindungi).
-   Catatan.
-   Status aktif/nonaktif.

Supplier dapat dihubungkan dengan transaksi pembelian. Supplier yang
sudah digunakan tidak boleh dihapus permanen.

### 4.3 Tab Transaksi

#### A. Pengeluaran

Digunakan untuk mencatat biaya operasional perusahaan.

Contoh:

-   Listrik.
-   Air.
-   Internet.
-   Sewa.
-   Transportasi.
-   Perlengkapan toko.
-   Biaya perawatan.
-   Biaya operasional lain.

Field:

-   Nomor pengeluaran.
-   Tanggal.
-   Outlet.
-   Kategori pengeluaran.
-   Deskripsi.
-   Nominal.
-   Metode pembayaran.
-   Akun kas/bank sumber dana.
-   Lampiran bukti (opsional).
-   Dibuat oleh.
-   Status.

Workflow:

1.  Admin membuat pengeluaran.
2.  Sistem memvalidasi kategori dan nominal.
3.  Admin menyimpan sebagai draft atau langsung memfinalisasi sesuai
    kebijakan.
4.  Saat difinalisasi, sistem mencatat dampak ke kas/bank dan jurnal
    akuntansi.
5.  Transaksi final tidak dapat diedit langsung; koreksi dilakukan
    melalui void/reversal yang tercatat.

#### B. Pembelian

Digunakan untuk mencatat pembelian barang dari supplier.

Field:

-   Nomor pembelian.
-   Tanggal pembelian.
-   Supplier.
-   Outlet.
-   Gudang penerima.
-   Daftar produk.
-   Kuantitas.
-   Harga beli.
-   Diskon (opsional).
-   Pajak (opsional).
-   Biaya tambahan (opsional).
-   Total.
-   Metode/status pembayaran.
-   Jatuh tempo jika kredit.
-   Catatan.
-   Lampiran dokumen (opsional).

Workflow:

1.  Admin membuat pembelian.
2.  Admin memilih supplier dan gudang penerima.
3.  Admin memasukkan produk dan kuantitas.
4.  Sistem menghitung subtotal, diskon, pajak, biaya tambahan, dan
    total.
5.  Pembelian disimpan sebagai draft.
6.  Saat pembelian difinalisasi/diterima, stok gudang bertambah.
7.  Sistem mencatat hutang supplier jika pembelian kredit.
8.  Pembayaran pembelian dicatat sebagai pembayaran keluar dan
    mengurangi hutang.
9.  Retur pembelian menjadi fitur lanjutan atau modul terpisah.

Status yang disarankan:

-   `draft`
-   `received` atau `posted`
-   `partially_paid`
-   `paid`
-   `voided`

Status dokumen dan status pembayaran sebaiknya dipisahkan agar tidak
mencampur proses penerimaan barang dengan pelunasan tagihan.

#### C. Penjualan

Penjualan dapat dilakukan oleh Admin maupun Kasir sesuai kebijakan
tenant. Kasir hanya dapat melakukan penjualan.

Field:

-   Nomor transaksi.
-   Tanggal dan waktu.
-   Outlet.
-   Gudang sumber stok.
-   Kasir/pengguna.
-   Member (opsional).
-   Daftar produk.
-   Kuantitas.
-   Harga jual saat transaksi.
-   Diskon item/transaksi (jika diizinkan).
-   Pajak (jika diaktifkan).
-   Subtotal.
-   Total.
-   Metode pembayaran.
-   Jumlah dibayar.
-   Kembalian.
-   Catatan.
-   Status transaksi.

Workflow:

1.  Kasir membuka halaman penjualan.
2.  Sistem menentukan outlet dan gudang sesuai penugasan kasir.
3.  Kasir mencari produk melalui nama, SKU, atau barcode.
4.  Kasir memasukkan kuantitas.
5.  Sistem memvalidasi stok dan harga.
6.  Kasir memilih member (opsional).
7.  Sistem menghitung total.
8.  Kasir memilih metode pembayaran.
9.  Kasir mengonfirmasi transaksi.
10. Backend menjalankan proses finalisasi dalam database transaction.
11. Stok berkurang dan stock movement tercatat.
12. Pembayaran serta jurnal akuntansi dicatat.
13. Sistem menghasilkan nomor transaksi dan struk.

MVP disarankan menggunakan pembayaran lunas saat transaksi. Pembayaran
parsial/piutang dapat ditambahkan setelah alur dasar stabil.

Metode pembayaran awal:

-   Tunai.
-   Transfer bank.
-   QRIS/manual.
-   Kartu atau metode lain yang dicatat sebagai metode pembayaran.

Pencatatan metode pembayaran di kasir tidak otomatis berarti aplikasi
memproses uang. Uang diterima oleh merchant melalui kanal pembayaran
masing-masing.

#### D. History Transaksi

Sediakan satu halaman riwayat transaksi dengan filter:

-   Rentang tanggal.
-   Jenis transaksi: pengeluaran, pembelian, penjualan.
-   Nomor transaksi.
-   Outlet.
-   Gudang jika relevan.
-   User/kasir.
-   Supplier/member.
-   Status dokumen.
-   Status pembayaran.
-   Metode pembayaran.
-   Rentang nominal.

Fitur:

-   Pencarian.
-   Sorting.
-   Pagination.
-   Detail transaksi.
-   Cetak atau unduh dokumen.
-   Export CSV/XLSX (sesuai izin).
-   Riwayat perubahan/status.
-   Aksi void/reversal hanya untuk Admin dengan validasi alasan dan
    audit log.

Kasir hanya dapat melihat transaksi miliknya atau transaksi outlet yang
diizinkan, sesuai konfigurasi tenant.

### 4.4 Tab Report

Laporan dibagi menjadi laporan operasional dan laporan akuntansi dasar.

#### A. Laporan Pengeluaran

-   Pengeluaran berdasarkan periode.
-   Pengeluaran berdasarkan kategori.
-   Pengeluaran berdasarkan outlet.
-   Pengeluaran berdasarkan metode pembayaran.
-   Tren pengeluaran bulanan.
-   Detail transaksi pengeluaran.

#### B. Laporan Pembelian

-   Pembelian berdasarkan periode.
-   Pembelian berdasarkan supplier.
-   Pembelian berdasarkan outlet/gudang.
-   Produk paling banyak dibeli.
-   Nilai pembelian.
-   Hutang supplier dan umur hutang jika pembelian kredit diaktifkan.
-   Riwayat pembayaran supplier.

#### C. Laporan Penjualan

-   Penjualan harian, mingguan, bulanan.
-   Penjualan berdasarkan outlet.
-   Penjualan berdasarkan kasir.
-   Penjualan berdasarkan produk/kategori.
-   Produk terlaris.
-   Rata-rata nilai transaksi.
-   Diskon dan pajak.
-   Metode pembayaran.
-   Retur/void jika fitur tersebut tersedia.
-   Margin kotor berdasarkan harga pokok penjualan.

#### D. Laporan Stok

-   Posisi stok per gudang.
-   Kartu stok.
-   Mutasi masuk dan keluar.
-   Stok minimum.
-   Stok bernilai.
-   Penyesuaian stok.
-   Selisih stok fisik dan sistem.

#### E. Laporan Akuntansi Dasar

Sistem menggunakan prinsip double-entry bookkeeping untuk transaksi yang
diposting. Setiap jurnal harus seimbang: total debit sama dengan total
kredit.

Laporan MVP:

1.  Ringkasan pendapatan dan beban.
2.  Laporan laba rugi sederhana.
3.  Ringkasan kas dan bank.
4.  Piutang pelanggan (jika penjualan kredit diaktifkan).
5.  Hutang supplier (jika pembelian kredit diaktifkan).
6.  Nilai persediaan.
7.  Jurnal umum/daftar jurnal.
8.  Buku besar sederhana.

**Catatan akuntansi:** laporan laba rugi tidak boleh dihitung hanya
dengan mengurangi total pembelian dari total penjualan. Pembelian barang
dagang masuk ke persediaan terlebih dahulu; beban pokok penjualan diakui
ketika barang terjual. Biaya operasional diakui sebagai beban sesuai
aturan akuntansi.

#### F. Desain Akuntansi

Tabel inti yang disarankan:

-   `accounts` --- bagan akun.
-   `journal_entries` --- header jurnal.
-   `journal_lines` --- baris debit/kredit.
-   `fiscal_periods` --- periode akuntansi.
-   `cash_accounts` --- kas/bank.
-   `payment_allocations` --- alokasi pembayaran ke transaksi.

Contoh jurnal penjualan tunai:

  Akun            Debit    Kredit
  ----------- --------- ---------
  Kas/Bank      100.000        \-
  Penjualan          \-   100.000

Contoh jurnal HPP ketika barang terjual:

  Akun                       Debit   Kredit
  ----------------------- -------- --------
  Harga Pokok Penjualan     60.000       \-
  Persediaan                    \-   60.000

Contoh pembelian barang secara tunai:

  Akun            Debit   Kredit
  ------------ -------- --------
  Persediaan     60.000       \-
  Kas/Bank           \-   60.000

Contoh pengeluaran listrik:

  Akun                Debit    Kredit
  --------------- --------- ---------
  Beban Listrik     150.000        \-
  Kas/Bank               \-   150.000

Jurnal aktual harus mempertimbangkan diskon, pajak, biaya tambahan,
pembayaran kredit, retur, dan metode valuasi persediaan.

MVP sebaiknya menetapkan satu metode valuasi persediaan yang konsisten,
misalnya weighted average/perpetual moving average. Jangan mencampur
metode tanpa desain akuntansi yang jelas.

### 4.5 Tab Sistem

#### A. User

Admin dapat:

-   Menambahkan user kasir.
-   Mengubah nama dan informasi user.
-   Mengaktifkan/nonaktifkan user.
-   Reset atau mengirim tautan pengaturan password.
-   Menentukan role.
-   Menugaskan kasir ke satu atau beberapa outlet.
-   Melihat aktivitas login dan transaksi user.

Field user:

-   Nama.
-   Email/username.
-   Nomor telepon (opsional).
-   Password (disimpan dalam bentuk hash).
-   Role.
-   Outlet yang ditugaskan.
-   Status.
-   Waktu login terakhir.

Aturan:

-   Admin tenant tidak dapat membuat Super Admin platform.
-   Kasir tidak dapat mengubah role sendiri.
-   User nonaktif tidak dapat login.
-   User yang memiliki riwayat transaksi tidak dihapus permanen.
-   Perubahan role dan penugasan outlet dicatat dalam audit log.

#### B. Pengaturan Tenant

-   Nama perusahaan.
-   Logo.
-   Alamat.
-   Nomor telepon.
-   Email.
-   Zona waktu.
-   Format nomor transaksi.
-   Pengaturan struk.
-   Pengaturan pajak.
-   Pengaturan metode pembayaran.
-   Pengaturan stok negatif (default: tidak diizinkan).

------------------------------------------------------------------------

## 5. Super Admin SaaS Empatra

Super Admin adalah aplikasi pengelolaan platform yang terpisah secara
logis dari panel tenant.

### 5.1 Dashboard Super Admin

-   Total tenant.
-   Tenant aktif.
-   Tenant trial.
-   Tenant expired.
-   Tenant suspended.
-   Subscription yang akan berakhir.
-   Invoice belum dibayar.
-   Pembayaran menunggu verifikasi.
-   Pendapatan berulang (MRR) berdasarkan pembayaran subscription yang
    valid.
-   Riwayat aktivitas platform.

### 5.2 Tenant Management

Data tenant:

-   Nama perusahaan.
-   Slug/kode tenant.
-   Email pemilik.
-   Nomor telepon.
-   Tanggal registrasi.
-   Status tenant.
-   Paket.
-   Status subscription.
-   Tanggal mulai dan berakhir.
-   Jumlah outlet, user, dan gudang.

Aksi Super Admin:

-   Membuat tenant.
-   Mengaktifkan/menangguhkan tenant.
-   Mengubah paket.
-   Memberikan trial.
-   Menambah masa trial.
-   Mengakhiri trial.
-   Melihat riwayat subscription.
-   Melihat invoice dan pembayaran.

### 5.3 Trial 14 Hari

Aturan awal:

-   Trial default berlangsung 14 hari.
-   Trial hanya dimulai ketika tenant diaktifkan atau sesuai kebijakan
    registrasi.
-   Super Admin dapat memberikan trial secara manual.
-   Super Admin dapat menentukan tanggal mulai dan durasi trial.
-   Perubahan masa trial harus tercatat.
-   Tenant tidak dapat memperpanjang trial sendiri.
-   Setelah trial berakhir, tenant diarahkan ke proses berlangganan.
-   Data tenant tidak dihapus saat trial berakhir.

Kebijakan pembatasan setelah trial:

-   Login owner/admin tetap tersedia untuk melihat tagihan dan mengelola
    subscription.
-   Aktivitas operasional baru dibatasi ketika masa tenggang berakhir.
-   Data historis tetap tersimpan dan dapat diekspor sesuai kebijakan.
-   Kasir tidak dapat melakukan transaksi jika tenant tidak memiliki
    akses operasional aktif.

### 5.4 Plan Management

Paket sebaiknya dapat dikonfigurasi, bukan hardcoded.

Contoh batas paket:

-   Jumlah outlet.
-   Jumlah gudang.
-   Jumlah user.
-   Jumlah kasir.
-   Fitur laporan.
-   Export data.
-   Fitur member.
-   Batas penyimpanan file.

Harga dan batas paket dapat berubah untuk pelanggan baru tanpa mengubah
kontrak subscription pelanggan lama secara diam-diam. Simpan snapshot
harga dan fitur saat subscription dibuat.

### 5.5 Manual Billing

Alur:

1.  Tenant memilih paket atau meminta perpanjangan.
2.  Sistem membuat invoice platform.
3.  Invoice menampilkan nomor, paket, periode, nominal, dan instruksi
    pembayaran.
4.  Tenant mentransfer ke rekening resmi Empatra.
5.  Tenant mengunggah bukti transfer.
6.  Status pembayaran menjadi `waiting_verification`.
7.  Super Admin memeriksa bukti.
8.  Super Admin menyetujui atau menolak dengan alasan.
9.  Jika disetujui, payment ditandai paid dan subscription
    diaktifkan/diperpanjang.
10. Semua tindakan masuk audit log.

Status invoice dan payment dipisahkan:

Invoice: - `draft` - `unpaid` - `partially_paid` (opsional) - `paid` -
`expired` - `voided`

Payment: - `submitted` - `verified` - `rejected`

Sistem tidak boleh memperpanjang subscription hanya karena tenant
mengunggah gambar bukti transfer. Aktivasi hanya setelah verifikasi
admin.

------------------------------------------------------------------------

## 6. Model Data dan Relasi

### 6.1 Strategi Multi-Tenant

Gunakan shared database dan shared schema dengan `tenant_id` pada
seluruh tabel bisnis tenant.

Tabel platform yang tidak dimiliki tenant, seperti daftar paket global,
dapat tidak memiliki `tenant_id`. Tabel transaksi, master data, user
tenant, outlet, gudang, stok, dan laporan harus terikat pada tenant.

Prinsip wajib:

-   Tenant aktif ditentukan dari session/domain/token yang tervalidasi,
    bukan dari input bebas pengguna.
-   Semua query tenant difilter berdasarkan tenant aktif.
-   Gunakan composite foreign key atau validasi relasi yang memastikan
    referensi tidak menyeberang tenant.
-   PostgreSQL Row-Level Security dipakai sebagai lapis kedua setelah filter
    aplikasi (keputusan Phase 1; lihat `docs/tenant-isolation.md`).
-   Cache, queue job, file path, export, dan pencarian harus memiliki
    konteks tenant.
-   Uji akses silang tenant secara eksplisit.

### 6.2 Daftar Tabel Inti

Daftar ini adalah rancangan awal dan dapat disesuaikan saat desain ERD.

**Platform:**

-   `tenants`
-   `tenant_settings`
-   `plans`
-   `plan_features` (diganti kolom batas dan fitur di `plans`; lihat `docs/phase-2-report.md`)
-   `subscriptions`
-   `subscription_histories` (tidak dibuat: riwayat adalah baris `subscriptions` dan `audit_logs`; lihat
    `docs/phase-2-report.md`)
-   `platform_invoices` (dibuat sebagai `invoices`, ditambah `invoice_counters` dan `platform_settings`; lihat
    `docs/phase-2-report.md`)
-   `platform_payments`
-   `platform_payment_proofs` (digabung ke `platform_payments`; lihat `docs/phase-2-report.md` D22)

**Tenant & Access:**

-   `users` (satu tabel untuk Super Admin dan user tenant; kolom `role` dan `tenant_id`,
    lihat keputusan D1 di `docs/phase-0-report.md`)
-   `roles`
-   `permissions`
-   `role_permissions`
-   `user_roles`
-   `user_outlets`

**Organization & Master:**

-   `outlets`
-   `warehouses`
-   `categories`
-   `units`
-   `products`
-   `product_prices` (opsional)
-   `members`
-   `suppliers`

**Inventory:**

-   `stocks`
-   `stock_movements`
-   `stock_adjustments`
-   `stock_adjustment_items`
-   `stock_transfers` (fase lanjutan)
-   `stock_transfer_items`

**Transactions:**

-   `expenses`
-   `expense_categories`
-   `purchases`
-   `purchase_items`
-   `purchase_payments`
-   `sales`
-   `sale_items`
-   `sale_payments`
-   `transaction_sequences`

**Accounting:**

-   `accounts`
-   `journal_entries`
-   `journal_lines`
-   `cash_accounts`
-   `fiscal_periods`

**Supporting:**

-   `attachments`
-   `activity_logs`
-   `audit_logs` (satu tabel untuk tenant dan platform; `tenant_id` kosong berarti tindakan
    platform, menggantikan `platform_audit_logs`; lihat `docs/tenant-isolation.md`)
-   `notifications`

### 6.3 Kolom Standar

Tabel bisnis umumnya memiliki:

-   `id`
-   `tenant_id`
-   `created_at`
-   `updated_at`
-   `created_by`
-   `updated_by`
-   `status` jika relevan

Tabel transaksi juga dapat memiliki:

-   `document_number`
-   `transaction_date`
-   `outlet_id`
-   `warehouse_id` jika relevan
-   `notes`
-   `posted_at`
-   `voided_at`
-   `voided_by`
-   `void_reason`

Gunakan UUID/ULID atau bigint secara konsisten. Pilihan final perlu
mempertimbangkan dukungan ORM dan migration Laravel Rust.

### 6.4 Konsistensi dan Constraint

-   Unique SKU per tenant.
-   Unique nomor dokumen per tenant dan jenis dokumen.
-   Unique kombinasi stok per tenant, gudang, dan produk.
-   Foreign key untuk seluruh relasi penting.
-   Check constraint untuk kuantitas dan nominal yang harus non-negatif.
-   Indeks untuk `tenant_id`, tanggal transaksi, outlet, status, dan
    nomor dokumen.
-   Gunakan decimal dengan presisi tetap untuk uang dan kuantitas
    pecahan.
-   Hindari menyimpan nilai hasil perhitungan yang bisa berbeda dari
    sumber tanpa aturan snapshot yang jelas.

------------------------------------------------------------------------

## 7. Aturan Bisnis Kritis

### 7.1 Stok

-   Stok dihitung per gudang, bukan hanya per tenant.
-   Penjualan mengurangi stok gudang sumber.
-   Pembelian yang sudah diterima menambah stok gudang tujuan.
-   Draft tidak mengubah stok.
-   Void/reversal harus menghasilkan stock movement pembalik, bukan
    menghapus riwayat.
-   Stok negatif ditolak secara default.
-   Perubahan stok manual harus menggunakan penyesuaian stok dengan
    alasan.
-   Semua mutasi harus dapat ditelusuri ke dokumen sumber.

### 7.2 Penjualan

-   Harga, nama produk, SKU, dan pajak disimpan sebagai snapshot pada
    item transaksi.
-   Harga transaksi tidak berubah ketika master produk diedit kemudian.
-   Finalisasi penjualan dan pengurangan stok dilakukan atomik.
-   Pembayaran harus cocok dengan total transaksi sesuai aturan metode
    pembayaran.
-   Transaksi final tidak boleh dihapus.
-   Pembatalan setelah finalisasi harus melalui void/refund/reversal
    sesuai kondisi pembayaran dan barang.

### 7.3 Pembelian

-   Penerimaan barang dan pembayaran supplier adalah dua proses yang
    berbeda.
-   Barang baru menambah stok setelah penerimaan difinalisasi.
-   Pembelian kredit menghasilkan hutang supplier.
-   Pembayaran supplier mengurangi hutang, bukan menambah/mengurangi
    stok.
-   Koreksi pembelian yang sudah diposting dilakukan melalui dokumen
    koreksi/retur.

### 7.4 Pengeluaran

-   Pengeluaran harus memiliki kategori.
-   Pengeluaran final menghasilkan pengurangan kas/bank dan jurnal
    beban.
-   Pengeluaran draft tidak mengubah saldo.
-   Pengeluaran final tidak boleh diedit atau dihapus langsung.

### 7.5 Akuntansi

-   Setiap transaksi yang diposting menghasilkan jurnal seimbang.
-   Jurnal yang sudah diposting tidak diedit langsung.
-   Koreksi dilakukan dengan reversal dan jurnal pengganti.
-   Periode yang sudah ditutup tidak menerima posting tanpa prosedur
    pembukaan kembali.
-   Laporan dibangun dari jurnal dan sumber transaksi yang konsisten.
-   Pemetaan akun untuk penjualan, HPP, persediaan, kas, hutang, pajak,
    diskon, dan biaya harus didefinisikan.

### 7.6 Nomor Dokumen

Nomor dokumen harus unik dalam tenant dan jenis transaksi. Contoh
format:

-   `SAL-2026-000001`
-   `PUR-2026-000001`
-   `EXP-2026-000001`

Nomor dibuat secara aman di backend menggunakan mekanisme
sequence/locking agar tidak bentrok ketika ada transaksi bersamaan.

------------------------------------------------------------------------

## 8. UX dan Halaman Utama

### 8.1 Admin Panel

Layout:

-   Sidebar navigasi.
-   Header dengan nama tenant dan outlet aktif.
-   Pemilih outlet jika user memiliki akses beberapa outlet.
-   Notifikasi.
-   Profil user.
-   Konten halaman.
-   Breadcrumb.

Halaman minimum:

1.  Login.
2.  Dashboard.
3.  Outlet list/create/edit/detail.
4.  Kategori list/create/edit.
5.  Produk list/create/edit/detail.
6.  Stok produk dan kartu stok.
7.  Member list/create/edit/detail.
8.  Supplier list/create/edit/detail.
9.  Pengeluaran list/create/detail.
10. Pembelian list/create/detail.
11. Penjualan list/create/detail.
12. History transaksi.
13. Laporan.
14. User list/create/edit.
15. Pengaturan tenant.
16. Subscription dan billing.

### 8.2 Kasir Panel

Kasir menggunakan tampilan khusus yang minim navigasi:

-   Header nama outlet dan kasir.
-   Search produk/barcode.
-   Grid atau daftar produk.
-   Keranjang belanja.
-   Ringkasan subtotal, diskon, pajak, total.
-   Pemilihan member.
-   Metode pembayaran.
-   Tombol proses pembayaran.
-   Tampilan transaksi berhasil.
-   Cetak/unduh struk.
-   Riwayat transaksi terbatas.

Desain harus nyaman untuk layar desktop/tablet dan mendukung keyboard.
Responsif untuk layar kecil menjadi pertimbangan.

### 8.3 Struk

Informasi minimal:

-   Logo dan nama perusahaan/outlet.
-   Alamat dan kontak.
-   Nomor transaksi.
-   Tanggal dan waktu.
-   Nama kasir.
-   Daftar item, kuantitas, dan harga.
-   Subtotal, diskon, pajak, total.
-   Metode pembayaran.
-   Jumlah dibayar dan kembalian.
-   Pesan footer yang dapat diatur tenant.

------------------------------------------------------------------------

## 9. Arsitektur Teknis

### 9.1 Pendekatan

Gunakan **Modular Monolith** untuk versi awal. Domain dipisahkan dalam
modul, tetapi berjalan dalam satu aplikasi dan satu deployment.

### 9.2 Stack yang Direncanakan

  -----------------------------------------------------------------------
  Area                                Teknologi
  ----------------------------------- -----------------------------------
  Backend                             Laravel Rust

  Bahasa                              Rust

  Frontend                            Inertia + React atau Vue

  Styling                             Tailwind CSS

  Database                            PostgreSQL

  Cache/Queue                         Redis jika dukungan runtime sudah
                                      tervalidasi

  File storage                        Local pada development, object
                                      storage pada production

  Deployment                          Linux VPS

  Version control                     Git

  Testing                             Unit, integration, feature, tenant
                                      isolation
  -----------------------------------------------------------------------

### 9.3 Frontend Decision

Inertia + React/Vue menjadi pilihan awal, tetapi sebelum implementasi
harus dibuat proof of concept untuk memastikan adapter, routing, asset
build, form handling, validation errors, authentication, dan server-side
rendering jika dibutuhkan benar-benar didukung oleh versi Laravel Rust
yang dipilih.

Pilih satu framework frontend saja untuk MVP: React **atau** Vue. Jangan
membangun keduanya sekaligus.

### 9.4 Struktur Modul Konseptual

``` text
app/
  Platform/
    Tenant/
    Plans/
    Subscriptions/
    Billing/
    PlatformUsers/

  Identity/
    Authentication/
    Authorization/
    Users/

  Organization/
    Outlets/
    Warehouses/

  Master/
    Products/
    Categories/
    Members/
    Suppliers/
    Units/

  Inventory/
    Stock/
    Movements/
    Adjustments/

  Transactions/
    Expenses/
    Purchases/
    Sales/
    History/

  Accounting/
    Accounts/
    Journals/
    Reports/

  Reporting/
    Dashboard/
    Exports/

  Shared/
    Audit/
    Notifications/
    Files/
```

Struktur folder final mengikuti konvensi Laravel Rust yang benar-benar
tersedia; susunan di atas adalah pemisahan domain, bukan klaim bahwa
framework menyediakan direktori tersebut secara default.

### 9.5 Alur Request

1.  Request masuk melalui router.
2.  Authentication memverifikasi identitas user.
3.  Tenant resolver menentukan tenant aktif.
4.  Subscription middleware memeriksa hak akses tenant.
5.  Authorization memeriksa role, permission, dan cakupan outlet.
6.  Validation memvalidasi input.
7.  Service/use case menjalankan aturan bisnis.
8.  Database transaction menyimpan perubahan.
9.  Audit/event dicatat.
10. Response dikirim ke frontend.

------------------------------------------------------------------------

## 10. Keamanan

Keamanan adalah persyaratan inti, bukan fitur tambahan.

-   Password wajib di-hash menggunakan algoritma yang direkomendasikan
    framework.
-   Gunakan proteksi CSRF untuk session-based web forms.
-   Gunakan rate limiting untuk login dan endpoint sensitif.
-   Validasi file upload berdasarkan MIME, ukuran, dan ekstensi.
-   Simpan bukti pembayaran dan dokumen di lokasi privat.
-   Jangan menampilkan file privat melalui URL publik permanen.
-   Terapkan authorization pada backend.
-   Terapkan tenant scoping pada semua query bisnis.
-   Audit perubahan role, harga, stok, pembayaran, dan transaksi.
-   Gunakan HTTPS di production.
-   Simpan secret di environment/secret manager, bukan repository.
-   Backup database secara terjadwal dan uji proses restore.
-   Gunakan prinsip least privilege untuk database dan service.
-   Hindari logging password, token, nomor rekening sensitif, atau data
    rahasia.

### 10.1 Pengujian Tenant Isolation

Wajib ada test untuk memastikan:

-   User Tenant A tidak dapat membaca produk Tenant B.
-   User Tenant A tidak dapat mengubah transaksi Tenant B.
-   Kasir tidak dapat mengakses endpoint Admin.
-   Kasir tidak dapat mengirim outlet_id milik outlet lain.
-   File Tenant A tidak dapat diunduh Tenant B.
-   Export dan laporan tidak mencampurkan data tenant.
-   Background job berjalan dengan tenant context yang benar.

------------------------------------------------------------------------

## 11. Testing dan Quality Assurance

### 11.1 Unit Test

-   Kalkulasi subtotal dan total.
-   Diskon dan pajak.
-   Perhitungan stok.
-   Perhitungan HPP.
-   Pembuatan jurnal.
-   Validasi subscription.
-   Perhitungan periode billing.

### 11.2 Feature/Integration Test

-   Login Admin dan Kasir.
-   CRUD master data.
-   Pembelian dan penerimaan barang.
-   Penjualan dan pembayaran.
-   Pengeluaran.
-   History dan filter.
-   Upload bukti pembayaran.
-   Verifikasi billing.
-   Trial dan expiry.
-   Laporan.

### 11.3 Concurrency Test

-   Dua kasir menjual stok terakhir secara bersamaan.
-   Dua pembelian diposting pada waktu bersamaan.
-   Nomor transaksi dibuat bersamaan.
-   Pembayaran yang sama dikirim/di-verify dua kali.
-   Request finalisasi transaksi diulang.

Sistem harus mencegah stok negatif yang tidak diizinkan, nomor dokumen
ganda, dan posting ganda.

------------------------------------------------------------------------

## 12. Tahapan Pengembangan

Pengerjaan dilakukan bertahap. Setiap fase harus memiliki hasil yang
dapat diuji sebelum melanjutkan.

### Phase 0 --- Framework Validation

Tujuan: memastikan Laravel Rust dapat menjalankan fondasi teknis yang
dibutuhkan.

Checklist:

-   [ ] Instalasi toolchain dan project.
-   [ ] Hello world dan routing.
-   [ ] PostgreSQL connection.
-   [ ] Migration dan ORM.
-   [ ] Authentication.
-   [ ] Session dan authorization.
-   [ ] File upload.
-   [ ] Inertia + React atau Vue proof of concept.
-   [ ] Database transaction dan row locking.
-   [ ] Build dan deployment binary pada Linux.
-   [ ] Queue/background job jika diperlukan.

**Output:** technical feasibility report dan starter project.

### Phase 1 --- Foundation

-   [x] Project structure.
-   [x] Database configuration.
-   [x] Authentication.
-   [x] Platform user.
-   [x] Tenant.
-   [x] Tenant resolver.
-   [x] Tenant isolation.
-   [x] Role dan permission (akses per area; izin per modul menyusul bersama modulnya).
-   [x] Admin layout.
-   [x] Kasir layout.
-   [x] Audit log dasar.

**Output:** tenant dapat dibuat dan user dapat login ke ruang tenant
yang benar.

### Phase 2 --- SaaS Management

-   [ ] Super Admin dashboard.
-   [ ] Tenant management.
-   [ ] Plan management.
-   [ ] Trial 14 hari.
-   [ ] Subscription.
-   [ ] Invoice platform.
-   [ ] Upload bukti pembayaran.
-   [ ] Verifikasi manual.
-   [ ] Expiry dan grace period.
-   [ ] Pembatasan akses berdasarkan subscription.

**Output:** tenant dapat memiliki dan memperpanjang subscription.

### Phase 3 --- Master Data

-   [ ] Outlet.
-   [ ] Warehouse.
-   [ ] Category.
-   [ ] Unit.
-   [ ] Product.
-   [ ] Member.
-   [ ] Supplier.
-   [ ] User kasir.
-   [ ] Penugasan kasir ke outlet.

**Output:** data dasar tenant siap digunakan.

### Phase 4 --- Inventory & Transactions

-   [ ] Stock ledger.
-   [ ] Stock adjustment.
-   [ ] Pembelian.
-   [ ] Penerimaan pembelian.
-   [ ] Pengeluaran.
-   [ ] Penjualan.
-   [ ] Pembayaran penjualan.
-   [ ] Struk.
-   [ ] History transaksi.
-   [ ] Void/reversal.

**Output:** proses bisnis POS berjalan end-to-end.

### Phase 5 --- Accounting & Reports

-   [ ] Chart of accounts.
-   [ ] Journal entries.
-   [ ] Journal lines.
-   [ ] Mapping transaksi ke akun.
-   [ ] Laporan penjualan.
-   [ ] Laporan pembelian.
-   [ ] Laporan pengeluaran.
-   [ ] Laporan stok.
-   [ ] Laba rugi sederhana.
-   [ ] Kas/bank.
-   [ ] Buku besar sederhana.
-   [ ] Export laporan.

**Output:** laporan dapat ditelusuri ke transaksi dan jurnal sumber.

### Phase 6 --- Hardening & Release

-   [ ] Security review.
-   [ ] Tenant isolation test.
-   [ ] Permission test.
-   [ ] Concurrency test.
-   [ ] Backup dan restore.
-   [ ] Monitoring.
-   [ ] Error handling.
-   [ ] Load test.
-   [ ] Deployment production.
-   [ ] Dokumentasi pengguna.
-   [ ] UAT dengan tenant percobaan.

**Output:** MVP siap diuji oleh pelanggan awal.

------------------------------------------------------------------------

## 13. Definisi MVP

MVP pertama dinyatakan layak diuji jika:

1.  Super Admin dapat membuat tenant.
2.  Super Admin dapat memberikan trial 14 hari.
3.  Tenant dapat login sebagai Admin.
4.  Admin dapat membuat outlet dan gudang.
5.  Admin dapat mengelola produk, kategori, member, dan supplier.
6.  Admin dapat membuat user Kasir dan menugaskan outlet.
7.  Kasir hanya dapat melakukan penjualan.
8.  Pembelian yang diterima menambah stok.
9.  Penjualan mengurangi stok.
10. Pengeluaran tercatat.
11. History transaksi dapat difilter.
12. Laporan penjualan, pembelian, pengeluaran, dan stok tersedia.
13. Jurnal akuntansi dasar terbentuk secara konsisten.
14. Tenant dapat membuat invoice subscription dan mengunggah bukti
    transfer.
15. Super Admin dapat memverifikasi pembayaran dan memperpanjang
    subscription.
16. Tenant tidak dapat mengakses data tenant lain.
17. Transaksi final tidak dapat dihapus atau diedit secara langsung.

------------------------------------------------------------------------

## 14. Risiko dan Keputusan yang Masih Terbuka

Hal-hal berikut harus diputuskan sebelum atau selama desain detail,
bukan diasumsikan diam-diam:

1.  **Jenis bisnis target:** retail umum, toko kelontong, minimarket,
    atau jenis usaha tertentu.
2.  **Metode HPP:** weighted average atau FIFO.
3.  **Penjualan kredit:** apakah masuk MVP atau hanya pembayaran lunas.
4.  **Retur penjualan:** prosedur, batas waktu, dan dampak stok/jurnal.
5.  **Retur pembelian:** prosedur dan dampak hutang/stok.
6.  **Transfer stok antar-gudang:** masuk MVP atau fase berikutnya.
7.  **Pajak:** apakah harga sudah termasuk pajak dan bagaimana
    konfigurasi pajak tenant.
8.  **Diskon:** siapa yang boleh memberi diskon dan batas maksimalnya.
9.  **Kasir lintas outlet:** apakah satu kasir boleh bertugas di
    beberapa outlet.
10. **Shift kasir:** apakah perlu buka/tutup shift dan cash drawer
    reconciliation.
11. **Pembayaran campuran:** apakah satu transaksi dapat dibayar dengan
    lebih dari satu metode.
12. **Perangkat cetak:** printer thermal, barcode scanner, dan ukuran
    struk.
13. **Offline mode:** apakah transaksi harus tetap berjalan ketika
    internet terputus.
14. **Paket dan harga:** nilai final, limit, grace period, serta
    kebijakan perubahan harga.
15. **Trial:** apakah setiap tenant otomatis mendapat trial atau hanya
    yang diberikan Super Admin.

------------------------------------------------------------------------

## 15. Prinsip Implementasi untuk AI Coding Agent

Dokumen ini menjadi sumber acuan utama selama pengembangan.

AI coding agent wajib:

-   Membaca blueprint sebelum mengubah kode.
-   Tidak mengarang API atau fitur Laravel Rust yang belum diverifikasi.
-   Memeriksa dokumentasi dan versi dependency yang benar.
-   Mengimplementasikan satu fase secara bertahap.
-   Tidak melewati validasi tenant pada query dan mutation.
-   Tidak menaruh business logic penting hanya di frontend.
-   Tidak mengubah transaksi final secara destruktif.
-   Menambahkan test untuk setiap business rule penting.
-   Menjelaskan migration dan dampaknya sebelum perubahan skema besar.
-   Tidak mengganti teknologi inti tanpa persetujuan.
-   Menjaga konsistensi nama tabel, model, status, dan relasi.
-   Melaporkan fitur yang belum didukung framework dan menawarkan
    alternatif yang terukur.

### Definition of Done untuk setiap fitur

Sebuah fitur dianggap selesai jika:

1.  Database migration tersedia.
2.  Validasi backend tersedia.
3.  Authorization tersedia.
4.  Tenant isolation diterapkan.
5.  UI sesuai role.
6.  Error state dan empty state tersedia.
7.  Audit log dibuat jika menyangkut tindakan sensitif.
8.  Test lulus.
9.  Dokumentasi penggunaan atau keputusan teknis diperbarui.

------------------------------------------------------------------------

## 16. Referensi Teknis

Dokumentasi perlu diperiksa kembali berdasarkan versi yang benar-benar
digunakan:

-   Laravel Rust Documentation: https://laravel.com/docs/rust
-   Laravel Rust Repository: https://github.com/laravel/rust
-   PostgreSQL Documentation: https://www.postgresql.org/docs/
-   Inertia.js Documentation: https://inertiajs.com/
-   React Documentation: https://react.dev/
-   Vue Documentation: https://vuejs.org/
-   Tailwind CSS Documentation: https://tailwindcss.com/docs

------------------------------------------------------------------------

## Penutup

Empatra POS dirancang sebagai produk SaaS multi-tenant dengan dua
pengalaman utama: Admin yang mengelola seluruh operasional perusahaan
dan Kasir yang berfokus pada transaksi penjualan.

Prioritas pengembangan bukan mengejar sebanyak mungkin fitur, melainkan
memastikan fondasi tenant isolation, kontrol akses, konsistensi stok,
transaksi keuangan, dan subscription benar-benar aman.

Blueprint ini adalah **versi awal untuk memulai analisis teknis dan
pengembangan**. Sebelum coding fitur bisnis, Phase 0 wajib membuktikan
kompatibilitas Laravel Rust dengan database, autentikasi, Inertia, file
upload, transaksi, dan deployment yang dibutuhkan.
