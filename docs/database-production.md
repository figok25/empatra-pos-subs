# Database di Production

Syarat dari `docs/tenant-isolation.md`: aplikasi tidak boleh terhubung sebagai superuser, karena superuser
melewati Row-Level Security. Tata letak role di bawah ini diuji pada PostgreSQL 16 dengan skema tiruan
(owner membuat tabel, role runtime membaca dan menulis).

## Role

| Role | Fungsi | Atribut |
|---|---|---|
| `empatra_owner` | Memiliki database dan tabel, menjalankan migrasi | `LOGIN` |
| `empatra_runtime` | Dipakai web server dan queue worker (`DATABASE_URL`) | `LOGIN NOSUPERUSER NOBYPASSRLS NOINHERIT` |
| `empatra_app` | Role tenant: `within_tenant` berpindah ke role ini dengan `SET LOCAL ROLE` | `NOLOGIN` |

## Penyiapan (sekali per lingkungan, sebagai superuser)

```sql
CREATE ROLE empatra_owner LOGIN PASSWORD '<password-owner>';
CREATE ROLE empatra_runtime LOGIN PASSWORD '<password-runtime>' NOSUPERUSER NOBYPASSRLS NOINHERIT;
CREATE ROLE empatra_app NOLOGIN;
GRANT empatra_app TO empatra_runtime;

CREATE DATABASE empatra OWNER empatra_owner;
\c empatra

GRANT USAGE ON SCHEMA public TO empatra_runtime, empatra_app;
ALTER DEFAULT PRIVILEGES FOR ROLE empatra_owner IN SCHEMA public
    GRANT SELECT, INSERT, UPDATE, DELETE ON TABLES TO empatra_runtime;
ALTER DEFAULT PRIVILEGES FOR ROLE empatra_owner IN SCHEMA public
    GRANT USAGE, SELECT ON SEQUENCES TO empatra_runtime;
```

Membuat `empatra_app` lebih dulu membuat migrasi `create_empatra_app_role` melewatinya, jadi pemilik database
tidak perlu hak `CREATEROLE`.

## Menjalankan

- Migrasi: `DATABASE_URL` memakai `empatra_owner`, hanya pada perintah migrasi saat deploy.
- Web dan worker: `DATABASE_URL` memakai `empatra_runtime`.

## Perilaku yang sudah terbukti

- Role runtime membaca `users`, `tenants`, dan tabel tanpa RLS lain (perlu untuk login).
- Di luar `within_tenant`, role runtime membaca nol baris dari tabel bisnis dan tulisannya ditolak. Lupa
  memakai scope menghasilkan data kosong atau error, bukan kebocoran.
- Di dalam scope tenant 1: hanya baris tenant 1 terlihat; menulis baris tenant lain ditolak; tabel tanpa
  grant ke `empatra_app` (misalnya `users`) tidak bisa dibaca.
- `audit_logs`: role runtime bisa menambah baris platform, tidak bisa menambah baris tenant di luar scope, dan
  `UPDATE` atau `DELETE` tidak mengenai baris apa pun.
- Tabel yang dibuat owner di migrasi berikutnya otomatis bisa diakses role runtime lewat default privileges.

## Yang perlu diingat

- `FORCE ROW LEVEL SECURITY` juga berlaku untuk owner. Migrasi yang mengisi data tabel bisnis harus berjalan
  di dalam scope tenant atau memakai superuser; jangan melemahkan policy demi migrasi.
- Setiap tabel bisnis baru: ikuti pola SQL di `docs/tenant-isolation.md` dan beri hak ke `empatra_app`
  di migrasinya sendiri.
- Hal ini belum dicoba dengan aplikasi sungguhan di staging pemilik; lakukan uji asap (`docs/staging-smoke-test.md`, termasuk bagian E
  untuk tabel bisnis) sebelum production. Skrip B10 sampai B21 sudah dijalankan sebagai `empatra_runtime` di PostgreSQL 17 sandbox
  dengan skema migrasi patch 3.6 (11 tabel ber-RLS, 28 migrasi).
