# Laporan Phase 0 — Validasi Framework

Status: **selesai** (8 Desember 2026). Kelanjutannya ada di `docs/phase-1-report.md`; bagian "Peta berkas" di sini sudah usang. Dokumen ini adalah ringkasan untuk sesi pengerjaan berikutnya.
Sumber acuan tetap `Empatra_POS_Blueprint_v1.md`, `AGENTS.md`, dan skill di `.agents/skills/`.
Kalau ada konflik, bagian "Keputusan" di bawah mengalahkan blueprint v1.

## 1. Kesimpulan

Laravel for Rust 0.2.0 layak dipakai untuk Empatra POS. Semua item checklist Phase 0 terbukti, kecuali dua hal
yang dicatat di bagian 5. Tidak ditemukan penghalang teknis.

| Item Phase 0 | Status | Bukti |
|---|---|---|
| Setup, PostgreSQL, migrasi | Terbukti | `cargo test`, `laravel migrate` lokal; `migrate --force` di CI Linux |
| Transaksi, rollback, constraint stok | Terbukti | `tests/db_transactions.rs` (4 test) |
| Row locking (query `lock_for_update`) | Sebagian | Query berjalan. **Kontensi dua koneksi belum dites** |
| Autentikasi dan session | Terbukti | `tests/auth.rs` (6 test) dan uji browser |
| Upload file privat | Terbukti | `tests/payment_proofs.rs` (4 test; dihapus di Phase 2 patch 5, dibuktikan ulang di `tests/billing.rs`) |
| Queue dan konteks tenant | Terbukti | `tests/queue_probe.rs` (4 test) dan uji worker sungguhan |
| Build dan deploy Linux | Terbukti | Workflow "Linux release build" run #3 hijau, artifact diperiksa |
| Inertia + React | Terbukti | Halaman Login dan Dashboard, `npm run build`, `types:check` |

Total 20 test otomatis, semua lulus di Windows (lokal) dan test Rust di CI Linux.

## 2. Keputusan

**D1 — Satu tabel `users` (dipilih: opsi A).**
Dokumentasi 0.2.0 menyatakan satu aplikasi mendaftarkan satu session guard untuk satu tipe user. Maka:

- Tabel `platform_users` dan `tenant_users` di blueprint 6.2 **diganti** satu tabel `users`
  dengan kolom `role` dan `tenant_id` (boleh kosong).
- Super Admin: `tenant_id` kosong. Admin Tenant dan Kasir: `tenant_id` terisi.
- Hak akses dicek lewat policy dan middleware, bukan lewat guard terpisah.
- Usulan pengaman (belum dibuat): constraint `CHECK ((role = 'super_admin') = (tenant_id IS NULL))`,
  supaya bug yang mengosongkan `tenant_id` tidak diam-diam memberi akses level platform.
- Blueprint 6.1 menyebut PostgreSQL Row-Level Security sebagai pertahanan tambahan. Dengan opsi A
  isolasi tenant bergantung pada filter `tenant_id` di aplikasi, jadi **putuskan RLS di awal Phase 1**.
- Bagian blueprint yang perlu diperbarui saat Phase 1: 3.1 sampai 3.4 (jenis pengguna) dan 6.2 (daftar tabel).

## 3. Temuan teknis

### 3.1 Lingkungan
- `laravel-rust` 0.2.0, Rust minimal 1.99 (edition 2024), PostgreSQL, Inertia + React + TypeScript,
  Vite+ (`vp`), Node 24 di CI. Nama biner: `empatra-pos`.
- Tidak ada pengecekan query ke database saat kompilasi, jadi `cargo build --release` tidak butuh database.
- `.cargo/config.toml` memindahkan build-dir ke `{cargo-cache-home}/build/laravel-rust`. CI menimpanya
  dengan `CARGO_BUILD_BUILD_DIR` agar cache bekerja.

### 3.2 Transaksi dan stok
- Pola: `db::transaction(async |_| { ... })`. `Ok` meng-commit, `Err` me-rollback.
- Pola stok yang dipakai: kunci baris dengan `.lock_for_update().value::<i64>("qty")`, cek aturan,
  ubah stok dan tulis stock movement dalam transaksi yang sama.
- Constraint `CHECK (qty >= 0)` bekerja sebagai pengaman kedua.
- Keterbatasan harness test: tiap test berjalan dalam satu transaksi besar yang tidak pernah di-commit,
  pada satu koneksi. `db::transaction` di dalam test menjadi savepoint. DDL PostgreSQL bersifat
  transaksional, sehingga tabel probe dibuat di dalam test dan hilang sendiri.
- Akibatnya, **dua transaksi yang saling menunggu tidak bisa dites di harness ini**. Rencana: pakai
  `outside_transaction()` (koneksi kedua yang benar-benar commit), dengan pembersihan data di akhir.
- Dokumentasi menyebut job dan event yang dikirim di dalam transaksi menunggu commit dan dibuang saat rollback.
  Belum diuji sendiri.

### 3.3 Autentikasi
- `src/http/handlers/auth.rs`: login dengan throttle 5 percobaan gagal per menit, kunci `email|ip`.
  Percobaan keenam mendapat status 429. `Redirect::intended` mengembalikan user ke halaman tujuan.
- Logout membersihkan session dan history Inertia.
- Route: `/login` memakai `RedirectIfAuthenticated`; `/dashboard`, `/logout`, dan `/payment-proofs`
  memakai `Authenticate` (lihat `src/routes/web.rs`).
- **Seeder bawaan membuat user lokal `test@example.com` / `password`. Hanya untuk development.**
  Ganti atau hapus sebelum ada lingkungan bersama.

### 3.4 Upload file
- `src/http/handlers/payment_proofs.rs`: JPEG, PNG, PDF, maksimal 2 MB. Jenis file diperiksa dari
  isi file, bukan dari nama.
- Disimpan di disk `local` yang privat (`storage/app/private`), tidak bisa diakses lewat URL
  (terbukti: permintaan langsung ke path-nya menjawab 404).
- Kepemilikan di spike ini dikodekan di path folder `payment-proofs/{user_id}/`. **Ini bukan desain
  final.** Versi sungguhan memakai tabel `attachments` dengan `tenant_id`, dan path harus memuat konteks tenant.
- `storage/` lokal hanya hidup di satu server dan bisa terhapus saat deploy. Di produksi pakai
  folder persisten di luar folder rilis (symlink) atau disk S3-compatible.

### 3.5 Queue
- Job didefinisikan dengan `#[derive(Queueable)]` dan `#[job]`, ditemukan otomatis, **tetapi hanya di
  modul yang dideklarasikan** (`src/lib.rs` dan `mod.rs`). Lupa baris `mod` tidak menimbulkan peringatan.
- Nilai `laravel::context::add("tenant", ...)` pada saat dispatch ikut ke job. Terbukti lintas proses:
  command `queue:probe` mengisi tenant, worker menulis `tenant=probe-tenant`.
- Di test, job berjalan di koneksi `sync` kecuali queue di-fake, jadi test tidak membuktikan lintas proses.
- Kode probe (`src/jobs/queue_probe.rs`, `src/console/queue_probe.rs`) **harus dihapus** begitu ada job sungguhan.

### 3.6 Build dan deploy Linux
- `.github/workflows/release.yml` (manual atau tag `v*`, runner `ubuntu-22.04`): build frontend, build
  rilis dengan `--locked`, kemas, tes asap, arsipkan.
- Tes asap menjalankan biner terkemas dengan PostgreSQL: `migrate --force`, `/up`, `/login`, dan satu file aset.
- Hasil pemeriksaan artifact run #3: checksum SHA-256 cocok; ELF 64-bit x86-64; arsip 18,4 MB, biner
  sekitar 60 MB (belum dicek apakah masih membawa simbol debug); butuh glibc minimal 2.34, jadi jalan di
  Ubuntu 22.04+ dan Debian 12+; hanya bergantung pada libc, libm, libgcc_s (tanpa OpenSSL); `key:generate`
  dan `list` dijalankan langsung di Linux dan berhasil.
- Isi arsip: `empatra-pos`, `public/`, `resources/views/`, `storage/`. Tidak ada `.env`.
- Di produksi Laravel hanya menjawab host yang ada di `APP_URL`; host lain mendapat 400, kecuali `/up`.

### 3.7 Checklist lingkungan produksi (dari `deployment.md`)
`APP_ENV=production`, `APP_DEBUG=false`, `APP_KEY` baru (`./empatra-pos key:generate --show`), `APP_URL`
berisi domain asli, `DATABASE_URL`, `SERVER_HOST`/`SERVER_PORT` sesuai proxy, `trust_proxies` di belakang
load balancer. Tiap deploy: ganti biner, `migrate --force`, restart server dan `queue:work`.
Jalankan server dan worker di bawah systemd. Jalankan scheduler lewat cron jika ada tugas terjadwal.

## 4. Pelajaran dan jebakan

- Windows: file `.exe` yang sedang berjalan tidak bisa diganti. `laravel dev` menjalankan `cargo run`
  untuk server dan queue sekaligus, sehingga worker bisa mati dengan `Access is denied (os error 5)`.
  Jalankan `target\debug\empatra-pos.exe queue:work` atau command lain langsung, dan hentikan worker
  sebelum `cargo build` atau `cargo test`.
- `cargo test <kata>` menyaring berdasarkan nama fungsi test. Untuk satu file test pakai
  `cargo test --test <nama_file>`.
- Jalankan `cargo fmt` dan `npm run check:fix` sebelum commit; CI menjalankan `cargo fmt --check`.
- `npm audit` melaporkan 2 temuan tingkat tinggi dari `vgpu` (animasi halaman Welcome bawaan starter),
  lewat `@modelcontextprotocol/server`. Jangan jalankan `npm audit fix --force` (mengubah `vgpu` ke
  0.3.0). Selesaikan dengan menghapus halaman Welcome, `vgpu`, `@vgpu/wgsl`, `resources/js/welcome/`,
  plugin `wgslVitePlugin` di `vite.config.ts`, dan `@vgpu/wgsl/wgsl-types` di `tsconfig.json`.
- Annotation di Actions: `actions/upload-artifact@v4` memakai Node 20 yang akan usang. Naikkan versinya nanti.

## 5. Yang belum terbukti dan sisa pekerjaan

1. Tes kontensi row locking dengan dua koneksi (blueprint 11.3).
2. Penanganan uang dan desimal (blueprint melarang float). Dokumentasi database memuat tipe `Decimal`;
   belum dicoba di proyek ini.
3. Bersih-bersih sebelum Phase 1 selesai: hapus kode probe queue, halaman Welcome dan `vgpu`, seeder `test@example.com`.
4. Strip simbol biner rilis jika ukuran menjadi masalah.
5. Isolasi tenant, role, dan permission belum disentuh sama sekali (Phase 1).
6. Lima belas keputusan terbuka di blueprint bagian 14 belum diputuskan. Tanyakan sebelum fitur terkait.

## 6. Usulan urutan Phase 1

Checklist blueprint bagian 12 (Phase 1): struktur proyek, konfigurasi database, autentikasi, platform user,
tenant, tenant resolver, tenant isolation, role dan permission, layout admin, layout kasir, audit log dasar.
Usulan pecahan patch kecil, satu fitur per patch:

1. Migration `tenants`; tambah `role` dan `tenant_id` ke `users` beserta constraint; seeder untuk
   Super Admin dan satu tenant demo.
2. Peran dan policy (Super Admin, Admin Tenant, Kasir) dengan test akses.
3. Tenant resolver: tenant aktif diambil dari user yang login (bukan dari input pengguna), disimpan
   ke context seperti pola di 3.5.
4. Isolasi tenant: helper query yang selalu memfilter `tenant_id`, test akses silang tenant (blueprint
   10.1), dan keputusan RLS.
5. Layout admin dan layout kasir (Inertia).
6. Audit log dasar.

## 7. Cara kerja antar-sesi

- Pengguna masih belajar Rust: jelaskan singkat konsep Rust yang dipakai di tiap patch.
- Setiap sesi memulai dari clone baru repo ini di sandbox (`git clone https://github.com/figok25/empatra-pos-subs.git`)
  agar patch dibuat terhadap commit yang benar. Jangan menumpuk patch di atas basis lokal yang tidak sama
  dengan repo pengguna.
- Sejak Phase 2 sandbox memakai Rust dan PostgreSQL sendiri (toolchain dan database dipasang dari conda-forge), jadi patch
  dikompilasi dan test dijalankan sebelum dikirim; pengguna tetap memverifikasi ulang di Windows. Disk sandbox terbatas:
  hapus salinan lama sebelum membuat clone baru. Jangan menulis API dari ingatan: ambil dokumentasi dan kode sumber versi yang sama dari crates.io:
  `https://static.crates.io/crates/laravel-rust/laravel-rust-0.2.0.crate` (folder `docs/`),
  `laravel-rust-database-0.2.0.crate` dan `laravel-rust-http-0.2.0.crate` untuk tanda tangan fungsi.
- Bentuk serah-terima: file patch (`git diff -U1`), diperiksa dengan `git apply --check` pada pohon bersih,
  lalu ringkasan: apa yang dibuat, ketidakpastian, perintah verifikasi, dan pesan commit.
- Perintah verifikasi standar di Windows:
  `cargo fmt`, `npm run check:fix`, `cargo test`, `cargo clippy --all-targets -- -D warnings`,
  `npm run types:check`, `npm run check`, `npm run build`.
- Untuk file YAML dan skrip shell, periksa sintaks (`yaml`, `bash -n`) sebelum dikirim.
- Patch ditulis kecil dan satu tujuan agar mudah di-commit dan dibalik.

## 8. Peta berkas hasil Phase 0

| Berkas | Fungsi | Nasib |
|---|---|---|
| `src/http/handlers/auth.rs`, `dashboard.rs`, `src/routes/web.rs` | Login, logout, dashboard terlindungi | Dipakai dan dikembangkan |
| `resources/js/pages/auth/Login.tsx`, `Dashboard.tsx` | Halaman Inertia | Dipakai dan dikembangkan |
| `src/http/handlers/payment_proofs.rs` | Spike upload privat | Dihapus di Phase 2 patch 5, diganti `platform_payments` |
| `src/jobs/queue_probe.rs`, `src/console/queue_probe.rs` | Probe queue | Hapus |
| `tests/auth.rs` | Test auth | Pertahankan |
| `tests/db_transactions.rs` | Pola test transaksi dengan tabel probe | Pertahankan sebagai contoh |
| `tests/payment_proofs.rs`, `tests/queue_probe.rs` | Test spike | Sesuaikan atau hapus bersama kodenya |
| `.github/workflows/release.yml` | Build rilis Linux | Pertahankan |
| `.gitignore` | Env, editor, log | Pertahankan |
