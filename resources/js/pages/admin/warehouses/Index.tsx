import { Link, router } from '@inertiajs/react';
import ListSearch from '../../../components/ListSearch';
import Pagination from '../../../components/Pagination';
import StatusNotice from '../../../components/StatusNotice';
import AdminLayout from '../../../layouts/AdminLayout';
import { listUrl } from '../../../lib/listUrl';
import type { Access } from '../../../types/access';
import type { ListFilters, PageOf } from '../../../types/list';
import type { Warehouse } from '../../../types/warehouse';

interface Props {
    name: string;
    tenant: string;
    access: Access;
    warehouses: PageOf<Warehouse>;
    filters: ListFilters;
}

const PATH = '/admin/warehouses';

export default function Index({ name, tenant, access, warehouses, filters }: Props) {
    function toggle(warehouse: Warehouse) {
        const action = warehouse.is_active ? 'Nonaktifkan' : 'Aktifkan';

        if (window.confirm(`${action} gudang ${warehouse.name}?`)) {
            if (warehouse.is_active) {
                router.delete(`${PATH}/${warehouse.id}/activation`);
            } else {
                router.post(`${PATH}/${warehouse.id}/activation`);
            }
        }
    }

    return (
        <AdminLayout tenant={tenant} name={name} access={access}>
            <div className="flex flex-wrap items-center justify-between gap-3">
                <div>
                    <h1 className="text-lg font-semibold">Gudang</h1>
                    <p className="mt-1 text-sm text-zinc-600">Tempat tenant menyimpan stok barang.</p>
                </div>
                <Link
                    href={`${PATH}/create`}
                    className="rounded-md bg-zinc-900 px-3 py-2 text-sm font-medium text-white"
                >
                    Tambah gudang
                </Link>
            </div>

            <ListSearch path={PATH} filters={filters} placeholder="Nama atau kode" />

            <div className="mt-4">
                <StatusNotice />
            </div>

            {warehouses.data.length === 0 ? (
                <p className="mt-2 text-sm text-zinc-600">
                    {filters.q || filters.status
                        ? 'Tidak ada gudang yang cocok.'
                        : 'Belum ada gudang. Tambahkan gudang pertama.'}
                </p>
            ) : (
                <div className="mt-2 overflow-x-auto rounded-lg border border-zinc-200 bg-white">
                    <table className="w-full text-left text-sm">
                        <thead className="border-b border-zinc-200 text-zinc-500">
                            <tr>
                                <th className="px-3 py-2 font-medium">Kode</th>
                                <th className="px-3 py-2 font-medium">Nama</th>
                                <th className="px-3 py-2 font-medium">Alamat</th>
                                <th className="px-3 py-2 font-medium">Status</th>
                                <th className="px-3 py-2" />
                            </tr>
                        </thead>
                        <tbody>
                            {warehouses.data.map((warehouse) => (
                                <tr key={warehouse.id} className="border-b border-zinc-100 last:border-0">
                                    <td className="px-3 py-2 whitespace-nowrap">{warehouse.code}</td>
                                    <td className="px-3 py-2">{warehouse.name}</td>
                                    <td className="px-3 py-2">{warehouse.address ?? '-'}</td>
                                    <td className="px-3 py-2">{warehouse.is_active ? 'Aktif' : 'Tidak aktif'}</td>
                                    <td className="px-3 py-2 text-right whitespace-nowrap">
                                        <Link href={`${PATH}/${warehouse.id}/edit`} className="underline">
                                            Ubah
                                        </Link>
                                        <button
                                            type="button"
                                            onClick={() => toggle(warehouse)}
                                            className="ml-3 underline"
                                        >
                                            {warehouse.is_active ? 'Nonaktifkan' : 'Aktifkan'}
                                        </button>
                                    </td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            )}

            <Pagination
                page={warehouses}
                noun="gudang"
                hrefFor={(page) => listUrl(PATH, { q: filters.q, status: filters.status }, page)}
            />
        </AdminLayout>
    );
}
