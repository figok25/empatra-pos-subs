import { Link, router } from '@inertiajs/react';
import ListSearch from '../../../components/ListSearch';
import Pagination from '../../../components/Pagination';
import StatusNotice from '../../../components/StatusNotice';
import AdminLayout from '../../../layouts/AdminLayout';
import { listUrl } from '../../../lib/listUrl';
import type { Access } from '../../../types/access';
import type { Category } from '../../../types/category';
import type { ListFilters, PageOf } from '../../../types/list';

interface Props {
    name: string;
    tenant: string;
    access: Access;
    categories: PageOf<Category>;
    filters: ListFilters;
}

const PATH = '/admin/categories';

export default function Index({ name, tenant, access, categories, filters }: Props) {
    function toggle(category: Category) {
        const action = category.is_active ? 'Nonaktifkan' : 'Aktifkan';

        if (window.confirm(`${action} kategori ${category.name}?`)) {
            if (category.is_active) {
                router.delete(`${PATH}/${category.id}/activation`);
            } else {
                router.post(`${PATH}/${category.id}/activation`);
            }
        }
    }

    return (
        <AdminLayout tenant={tenant} name={name} access={access}>
            <div className="flex flex-wrap items-center justify-between gap-3">
                <div>
                    <h1 className="text-lg font-semibold">Kategori</h1>
                    <p className="mt-1 text-sm text-zinc-600">
                        Pengelompokan produk, misalnya Minuman atau Makanan ringan.
                    </p>
                </div>
                <Link
                    href={`${PATH}/create`}
                    className="rounded-md bg-zinc-900 px-3 py-2 text-sm font-medium text-white"
                >
                    Tambah kategori
                </Link>
            </div>

            <ListSearch path={PATH} filters={filters} placeholder="Nama atau kode" />

            <div className="mt-4">
                <StatusNotice />
            </div>

            {categories.data.length === 0 ? (
                <p className="mt-2 text-sm text-zinc-600">
                    {filters.q || filters.status
                        ? 'Tidak ada kategori yang cocok.'
                        : 'Belum ada kategori. Tambahkan kategori pertama.'}
                </p>
            ) : (
                <div className="mt-2 overflow-x-auto rounded-lg border border-zinc-200 bg-white">
                    <table className="w-full text-left text-sm">
                        <thead className="border-b border-zinc-200 text-zinc-500">
                            <tr>
                                <th className="px-3 py-2 font-medium">Nama</th>
                                <th className="px-3 py-2 font-medium">Kode</th>
                                <th className="px-3 py-2 font-medium">Status</th>
                                <th className="px-3 py-2" />
                            </tr>
                        </thead>
                        <tbody>
                            {categories.data.map((category) => (
                                <tr key={category.id} className="border-b border-zinc-100 last:border-0">
                                    <td className="px-3 py-2">{category.name}</td>
                                    <td className="px-3 py-2 whitespace-nowrap">{category.code ?? '-'}</td>
                                    <td className="px-3 py-2">{category.is_active ? 'Aktif' : 'Tidak aktif'}</td>
                                    <td className="px-3 py-2 text-right whitespace-nowrap">
                                        <Link href={`${PATH}/${category.id}/edit`} className="underline">
                                            Ubah
                                        </Link>
                                        <button
                                            type="button"
                                            onClick={() => toggle(category)}
                                            className="ml-3 underline"
                                        >
                                            {category.is_active ? 'Nonaktifkan' : 'Aktifkan'}
                                        </button>
                                    </td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            )}

            <Pagination
                page={categories}
                noun="kategori"
                hrefFor={(page) => listUrl(PATH, { q: filters.q, status: filters.status }, page)}
            />
        </AdminLayout>
    );
}
