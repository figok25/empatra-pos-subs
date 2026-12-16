import { Link, router } from '@inertiajs/react';
import ListSearch from '../../../components/ListSearch';
import Pagination from '../../../components/Pagination';
import StatusNotice from '../../../components/StatusNotice';
import AdminLayout from '../../../layouts/AdminLayout';
import { listUrl } from '../../../lib/listUrl';
import type { Access } from '../../../types/access';
import type { ListFilters, PageOf } from '../../../types/list';
import type { Outlet } from '../../../types/outlet';

interface Props {
    name: string;
    tenant: string;
    access: Access;
    outlets: PageOf<Outlet>;
    /** The default warehouses of the outlets on this page. */
    warehouses: { id: number; name: string }[];
    usage: { active: number; max: number | null };
    filters: ListFilters;
}

const PATH = '/admin/outlets';

export default function Index({ name, tenant, access, outlets, warehouses, usage, filters }: Props) {
    const full = usage.max !== null && usage.active >= usage.max;

    function toggle(outlet: Outlet) {
        const action = outlet.is_active ? 'Nonaktifkan' : 'Aktifkan';

        if (window.confirm(`${action} outlet ${outlet.name}?`)) {
            if (outlet.is_active) {
                router.delete(`${PATH}/${outlet.id}/activation`);
            } else {
                router.post(`${PATH}/${outlet.id}/activation`);
            }
        }
    }

    return (
        <AdminLayout tenant={tenant} name={name} access={access}>
            <div className="flex flex-wrap items-center justify-between gap-3">
                <div>
                    <h1 className="text-lg font-semibold">Outlet</h1>
                    <p className="mt-1 text-sm text-zinc-600">
                        Outlet aktif: {usage.active}
                        {usage.max !== null ? ` dari ${usage.max}` : ' (tanpa batas)'}.
                        {full && (
                            <>
                                {' '}
                                <Link href="/admin/billing/invoices/create" className="underline">
                                    Perpanjang atau pilih paket
                                </Link>{' '}
                                untuk menambah outlet.
                            </>
                        )}
                    </p>
                </div>
                <Link
                    href={`${PATH}/create`}
                    className="rounded-md bg-zinc-900 px-3 py-2 text-sm font-medium text-white"
                >
                    Tambah outlet
                </Link>
            </div>

            <ListSearch path={PATH} filters={filters} placeholder="Nama atau kode" />

            <div className="mt-4">
                <StatusNotice />
            </div>

            {outlets.data.length === 0 ? (
                <p className="mt-2 text-sm text-zinc-600">
                    {filters.q || filters.status
                        ? 'Tidak ada outlet yang cocok.'
                        : 'Belum ada outlet. Tambahkan outlet pertama.'}
                </p>
            ) : (
                <div className="mt-2 overflow-x-auto rounded-lg border border-zinc-200 bg-white">
                    <table className="w-full text-left text-sm">
                        <thead className="border-b border-zinc-200 text-zinc-500">
                            <tr>
                                <th className="px-3 py-2 font-medium">Kode</th>
                                <th className="px-3 py-2 font-medium">Nama</th>
                                <th className="px-3 py-2 font-medium">Telepon</th>
                                <th className="px-3 py-2 font-medium">Penanggung jawab</th>
                                <th className="px-3 py-2 font-medium">Gudang default</th>
                                <th className="px-3 py-2 font-medium">Status</th>
                                <th className="px-3 py-2" />
                            </tr>
                        </thead>
                        <tbody>
                            {outlets.data.map((outlet) => (
                                <tr key={outlet.id} className="border-b border-zinc-100 last:border-0">
                                    <td className="px-3 py-2 whitespace-nowrap">{outlet.code}</td>
                                    <td className="px-3 py-2">{outlet.name}</td>
                                    <td className="px-3 py-2">{outlet.phone ?? '-'}</td>
                                    <td className="px-3 py-2">{outlet.manager_name ?? '-'}</td>
                                    <td className="px-3 py-2">
                                        {warehouses.find((warehouse) => warehouse.id === outlet.default_warehouse_id)
                                            ?.name ?? '-'}
                                    </td>
                                    <td className="px-3 py-2">{outlet.is_active ? 'Aktif' : 'Tidak aktif'}</td>
                                    <td className="px-3 py-2 text-right whitespace-nowrap">
                                        <Link href={`${PATH}/${outlet.id}/edit`} className="underline">
                                            Ubah
                                        </Link>
                                        <button type="button" onClick={() => toggle(outlet)} className="ml-3 underline">
                                            {outlet.is_active ? 'Nonaktifkan' : 'Aktifkan'}
                                        </button>
                                    </td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            )}

            <Pagination
                page={outlets}
                noun="outlet"
                hrefFor={(page) => listUrl(PATH, { q: filters.q, status: filters.status }, page)}
            />
        </AdminLayout>
    );
}
