# Hasil uji pemilik patch 4.5, 22 Desember 2026

Dijalankan oleh pemilik proyek di komputernya: Windows, PostgreSQL lokal, database `empatra_pos` (bukan staging tiruan seperti
15 dan 18 Desember). Seluruh tabel milik `postgres` (`select tableowner, count(*) from pg_tables where schemaname = 'public'`:
`postgres | 39`), tidak ada yang dibuat oleh `empatra_owner`.

## Hasil

| Butir | Hasil | Catatan |
|---|---|---|
| `cargo test` | OK | 334 lulus, 0 gagal (sama dengan hitungan di sandbox: 326 + 8) |
| `\d sales`, `\d sale_items`, `\d sale_payments` | OK | kolom, `CHECK`, kunci asing gabungan, dan kebijakan RLS yang dipaksa sesuai migrasi |
| `staging-checks-owner.sql` A1 sampai A5 | OK | 3 role; 23 tabel `rls=t force=t`; 25 kebijakan; `empatra_app` memegang hak sesuai rancangan (23 baris: 18 hak penuh dan 5 tambah-saja) |
| A6 | Kosong (0 baris) | Wajar di database ini: tabel dibuat oleh `postgres`, sehingga `ALTER DEFAULT PRIVILEGES FOR ROLE empatra_owner` (`docs/database-production.md`) tidak berlaku dan `empatra_runtime` tidak punya hak langsung pada tabel mana pun. Jalur aplikasi memakai `SET ROLE empatra_app`. A6 hanya bermakna pada database yang migrasinya dijalankan sebagai `empatra_owner`; belum dibuktikan untuk tabel `sales*` (butir 41) |
| A7, A9 sampai A15 | OK | A8 = 41 migrasi; A9 `platform_rows` 90; A10 sampai A13 kosong; `failed_jobs = 0`; A15 tepat empat tabel |
| A16 | OK | 23 indeks (22 tabel bisnis dan `users`) |
| A17 | OK | 26 kunci asing gabungan |
| `concurrency-checks.sh` sebagai `empatra_runtime` | OK | C1 menunggu 1659 ms dan melihat 0.000, lalu `CHECK` menolak pengurangan nekat; C2 tanpa deadlock; C3 (kontrol) deadlock; C4 1621 ms; C5 1769 ms dan nomor 1; **C6 1641 ms dan melihat 1 penjualan**; **C6b melihat 0 dan gagal di `sales_tenant_id_idempotency_key_unique`** |

## Perubahan oleh pemilik

`docs/concurrency-checks.sh` dibuat memakai `PROBE_ADMIN_URL` (koneksi pemilik) untuk membuat dan menghapus tenant uji, karena
`empatra_runtime` tidak boleh menyentuh tabel `tenants`; `cleanup` menghapus juga `sales` dan `outlets`. Perubahan itu benar dan
sudah ada di `main`; kepala skrip kini menjelaskannya.

## Belum terbukti

Aksi Rust di bawah permintaan serentak sungguhan, yaitu klik ganda dan dua kasir pada stok terakhir (butir 28 dan 40, menunggu
layar kasir); blok runtime B untuk `sales`, `sale_items`, dan `sale_payments` (butir 41); A6 pada database dengan pemilik tabel
`empatra_owner`.
