import { Link, router } from '@inertiajs/react';
import ListSearch from '../../../components/ListSearch';
import Pagination from '../../../components/Pagination';
import StatusNotice from '../../../components/StatusNotice';
import AdminLayout from '../../../layouts/AdminLayout';
import { listUrl } from '../../../lib/listUrl';
import type { Access } from '../../../types/access';
import type { ListFilters, PageOf } from '../../../types/list';
import type { Supplier } from '../../../types/supplier';

interface Props {
    name: string;
    tenant: string;
    access: Access;
    suppliers: PageOf<Supplier>;
    filters: ListFilters;
}

const PATH = '/admin/suppliers';

export default function Index({ name, tenant, access, suppliers, filters }: Props) {
    function toggle(supplier: Supplier) {
        const action = supplier.is_active ? 'Nonaktifkan' : 'Aktifkan';

        if (window.confirm(`${action} supplier ${supplier.name}?`)) {
            if (supplier.is_active) {
                router.delete(`${PATH}/${supplier.id}/activation`);
            } else {
                router.post(`${PATH}/${supplier.id}/activation`);
            }
        }
    }

    return (
        <AdminLayout tenant={tenant} name={name} access={access}>
            <div className="flex flex-wrap items-center justify-between gap-3">
                <div>
                    <h1 className="text-lg font-semibold">Supplier</h1>
                    <p className="mt-1 text-sm text-zinc-600">Tempat tenant membeli barang.</p>
                </div>
                <Link
                    href={`${PATH}/create`}
                    className="rounded-md bg-zinc-900 px-3 py-2 text-sm font-medium text-white"
                >
                    Tambah supplier
                </Link>
            </div>

            <ListSearch path={PATH} filters={filters} placeholder="Nama, kode, kontak, atau telepon" />

            <div className="mt-4">
                <StatusNotice />
            </div>

            {suppliers.data.length === 0 ? (
                <p className="mt-2 text-sm text-zinc-600">
                    {filters.q || filters.status
                        ? 'Tidak ada supplier yang cocok.'
                        : 'Belum ada supplier. Tambahkan supplier pertama.'}
                </p>
            ) : (
                <div className="mt-2 overflow-x-auto rounded-lg border border-zinc-200 bg-white">
                    <table className="w-full text-left text-sm">
                        <thead className="border-b border-zinc-200 text-zinc-500">
                            <tr>
                                <th className="px-3 py-2 font-medium">Kode</th>
                                <th className="px-3 py-2 font-medium">Nama</th>
                                <th className="px-3 py-2 font-medium">Kontak</th>
                                <th className="px-3 py-2 font-medium">Telepon</th>
                                <th className="px-3 py-2 font-medium">Status</th>
                                <th className="px-3 py-2" />
                            </tr>
                        </thead>
                        <tbody>
                            {suppliers.data.map((supplier) => (
                                <tr key={supplier.id} className="border-b border-zinc-100 last:border-0">
                                    <td className="px-3 py-2">{supplier.code}</td>
                                    <td className="px-3 py-2">{supplier.name}</td>
                                    <td className="px-3 py-2">{supplier.contact_person ?? '-'}</td>
                                    <td className="px-3 py-2">{supplier.phone ?? '-'}</td>
                                    <td className="px-3 py-2">{supplier.is_active ? 'Aktif' : 'Tidak aktif'}</td>
                                    <td className="px-3 py-2 text-right whitespace-nowrap">
                                        <Link href={`${PATH}/${supplier.id}/edit`} className="underline">
                                            Ubah
                                        </Link>
                                        <button
                                            type="button"
                                            onClick={() => toggle(supplier)}
                                            className="ml-3 underline"
                                        >
                                            {supplier.is_active ? 'Nonaktifkan' : 'Aktifkan'}
                                        </button>
                                    </td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            )}

            <Pagination
                page={suppliers}
                noun="supplier"
                hrefFor={(page) => listUrl(PATH, { q: filters.q, status: filters.status }, page)}
            />
        </AdminLayout>
    );
}
