import { Link, router } from '@inertiajs/react';
import ListSearch from '../../../components/ListSearch';
import Pagination from '../../../components/Pagination';
import StatusNotice from '../../../components/StatusNotice';
import AdminLayout from '../../../layouts/AdminLayout';
import { listUrl } from '../../../lib/listUrl';
import type { Access } from '../../../types/access';
import type { ListFilters, PageOf } from '../../../types/list';
import type { Unit } from '../../../types/unit';

interface Props {
    name: string;
    tenant: string;
    access: Access;
    units: PageOf<Unit>;
    filters: ListFilters;
}

const PATH = '/admin/units';

export default function Index({ name, tenant, access, units, filters }: Props) {
    function toggle(unit: Unit) {
        const action = unit.is_active ? 'Nonaktifkan' : 'Aktifkan';

        if (window.confirm(`${action} satuan ${unit.name}?`)) {
            if (unit.is_active) {
                router.delete(`${PATH}/${unit.id}/activation`);
            } else {
                router.post(`${PATH}/${unit.id}/activation`);
            }
        }
    }

    return (
        <AdminLayout tenant={tenant} name={name} access={access}>
            <div className="flex flex-wrap items-center justify-between gap-3">
                <div>
                    <h1 className="text-lg font-semibold">Satuan</h1>
                    <p className="mt-1 text-sm text-zinc-600">
                        Cara produk dihitung, misalnya Pcs, Kilogram, atau Botol.
                    </p>
                </div>
                <Link
                    href={`${PATH}/create`}
                    className="rounded-md bg-zinc-900 px-3 py-2 text-sm font-medium text-white"
                >
                    Tambah satuan
                </Link>
            </div>

            <ListSearch path={PATH} filters={filters} placeholder="Nama atau singkatan" />

            <div className="mt-4">
                <StatusNotice />
            </div>

            {units.data.length === 0 ? (
                <p className="mt-2 text-sm text-zinc-600">
                    {filters.q || filters.status
                        ? 'Tidak ada satuan yang cocok.'
                        : 'Belum ada satuan. Tambahkan satuan pertama.'}
                </p>
            ) : (
                <div className="mt-2 overflow-x-auto rounded-lg border border-zinc-200 bg-white">
                    <table className="w-full text-left text-sm">
                        <thead className="border-b border-zinc-200 text-zinc-500">
                            <tr>
                                <th className="px-3 py-2 font-medium">Nama</th>
                                <th className="px-3 py-2 font-medium">Singkatan</th>
                                <th className="px-3 py-2 font-medium">Status</th>
                                <th className="px-3 py-2" />
                            </tr>
                        </thead>
                        <tbody>
                            {units.data.map((unit) => (
                                <tr key={unit.id} className="border-b border-zinc-100 last:border-0">
                                    <td className="px-3 py-2">{unit.name}</td>
                                    <td className="px-3 py-2 whitespace-nowrap">{unit.abbreviation}</td>
                                    <td className="px-3 py-2">{unit.is_active ? 'Aktif' : 'Tidak aktif'}</td>
                                    <td className="px-3 py-2 text-right whitespace-nowrap">
                                        <Link href={`${PATH}/${unit.id}/edit`} className="underline">
                                            Ubah
                                        </Link>
                                        <button type="button" onClick={() => toggle(unit)} className="ml-3 underline">
                                            {unit.is_active ? 'Nonaktifkan' : 'Aktifkan'}
                                        </button>
                                    </td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            )}

            <Pagination
                page={units}
                noun="satuan"
                hrefFor={(page) => listUrl(PATH, { q: filters.q, status: filters.status }, page)}
            />
        </AdminLayout>
    );
}
