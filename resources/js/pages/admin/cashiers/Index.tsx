import { Link, router } from '@inertiajs/react';
import ListSearch from '../../../components/ListSearch';
import Pagination from '../../../components/Pagination';
import StatusNotice from '../../../components/StatusNotice';
import AdminLayout from '../../../layouts/AdminLayout';
import { listUrl } from '../../../lib/listUrl';
import type { Access } from '../../../types/access';
import type { AssignedOutlet, Cashier } from '../../../types/cashier';
import type { ListFilters, PageOf } from '../../../types/list';

interface Props {
    name: string;
    tenant: string;
    access: Access;
    cashiers: PageOf<Cashier>;
    /** The outlets each cashier on this page is assigned to. */
    assignments: { user_id: number; outlets: AssignedOutlet[] }[];
    usage: { active: number; max: number | null };
    filters: ListFilters;
}

const PATH = '/admin/cashiers';

export default function Index({ name, tenant, access, cashiers, assignments, usage, filters }: Props) {
    const full = usage.max !== null && usage.active >= usage.max;

    function toggle(cashier: Cashier) {
        const active = cashier.deactivated_at === null;
        const action = active ? 'Nonaktifkan' : 'Aktifkan';

        if (window.confirm(`${action} kasir ${cashier.name}?`)) {
            if (active) {
                router.delete(`${PATH}/${cashier.id}/activation`);
            } else {
                router.post(`${PATH}/${cashier.id}/activation`);
            }
        }
    }

    function outletsOf(cashier: Cashier) {
        const list = assignments.find((item) => item.user_id === cashier.id)?.outlets ?? [];

        if (list.length === 0) {
            return 'Belum ditugaskan';
        }

        return list.map((outlet) => (outlet.is_active ? outlet.name : `${outlet.name} (nonaktif)`)).join(', ');
    }

    return (
        <AdminLayout tenant={tenant} name={name} access={access}>
            <div className="flex flex-wrap items-center justify-between gap-3">
                <div>
                    <h1 className="text-lg font-semibold">Akun kasir</h1>
                    <p className="mt-1 text-sm text-zinc-600">
                        Pengguna aktif (admin dan kasir): {usage.active}
                        {usage.max !== null ? ` dari ${usage.max}` : ' (tanpa batas)'}.
                        {full && (
                            <>
                                {' '}
                                <Link href="/admin/billing/invoices/create" className="underline">
                                    Perpanjang atau pilih paket
                                </Link>{' '}
                                untuk menambah kasir.
                            </>
                        )}
                    </p>
                </div>
                <Link
                    href={`${PATH}/create`}
                    className="rounded-md bg-zinc-900 px-3 py-2 text-sm font-medium text-white"
                >
                    Tambah kasir
                </Link>
            </div>

            <ListSearch path={PATH} filters={filters} placeholder="Nama atau email" />

            <div className="mt-4">
                <StatusNotice />
            </div>

            {cashiers.data.length === 0 ? (
                <p className="mt-2 text-sm text-zinc-600">
                    {filters.q || filters.status
                        ? 'Tidak ada kasir yang cocok.'
                        : 'Belum ada kasir. Tambahkan kasir pertama.'}
                </p>
            ) : (
                <div className="mt-2 overflow-x-auto rounded-lg border border-zinc-200 bg-white">
                    <table className="w-full text-left text-sm">
                        <thead className="border-b border-zinc-200 text-zinc-500">
                            <tr>
                                <th className="px-3 py-2 font-medium">Nama</th>
                                <th className="px-3 py-2 font-medium">Email</th>
                                <th className="px-3 py-2 font-medium">Outlet</th>
                                <th className="px-3 py-2 font-medium">Status</th>
                                <th className="px-3 py-2" />
                            </tr>
                        </thead>
                        <tbody>
                            {cashiers.data.map((cashier) => (
                                <tr key={cashier.id} className="border-b border-zinc-100 last:border-0">
                                    <td className="px-3 py-2">{cashier.name}</td>
                                    <td className="px-3 py-2">{cashier.email}</td>
                                    <td className="px-3 py-2">{outletsOf(cashier)}</td>
                                    <td className="px-3 py-2">
                                        {cashier.deactivated_at === null ? 'Aktif' : 'Tidak aktif'}
                                    </td>
                                    <td className="px-3 py-2 text-right whitespace-nowrap">
                                        <Link href={`${PATH}/${cashier.id}/edit`} className="underline">
                                            Ubah
                                        </Link>
                                        <Link href={`${PATH}/${cashier.id}/password`} className="ml-3 underline">
                                            Kata sandi
                                        </Link>
                                        <button
                                            type="button"
                                            onClick={() => toggle(cashier)}
                                            className="ml-3 underline"
                                        >
                                            {cashier.deactivated_at === null ? 'Nonaktifkan' : 'Aktifkan'}
                                        </button>
                                    </td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            )}

            <Pagination
                page={cashiers}
                noun="kasir"
                hrefFor={(page) => listUrl(PATH, { q: filters.q, status: filters.status }, page)}
            />
        </AdminLayout>
    );
}
