import { Link } from '@inertiajs/react';
import PlatformLayout from '../../../layouts/PlatformLayout';
import type { Plan } from '../../../types/plan';

interface Props {
    name: string;
    status?: string | null;
    plans: Plan[];
}

const rupiah = new Intl.NumberFormat('id-ID', { style: 'currency', currency: 'IDR', maximumFractionDigits: 0 });

const limit = (value: number | null) => (value === null ? 'Tak terbatas' : value.toLocaleString('id-ID'));

function featureLabels(plan: Plan) {
    return [plan.has_members && 'Member', plan.has_export && 'Ekspor', plan.has_accounting_reports && 'Akuntansi']
        .filter(Boolean)
        .join(', ');
}

export default function Index({ name, status, plans }: Props) {
    return (
        <PlatformLayout name={name}>
            {status && (
                <p role="status" className="mb-4 rounded-md bg-green-50 px-3 py-2 text-sm text-green-800">
                    {status}
                </p>
            )}

            <div className="flex items-center justify-between gap-4">
                <h1 className="text-lg font-semibold">Paket</h1>
                <Link
                    href="/platform/plans/create"
                    className="rounded-md bg-zinc-900 px-3 py-2 text-sm font-medium text-white"
                >
                    Tambah paket
                </Link>
            </div>

            {plans.length === 0 ? (
                <p className="mt-4 text-sm text-zinc-600">Belum ada paket. Tambahkan paket pertama.</p>
            ) : (
                <div className="mt-4 overflow-x-auto rounded-lg border border-zinc-200 bg-white">
                    <table className="w-full text-left text-sm">
                        <thead className="border-b border-zinc-200 text-zinc-500">
                            <tr>
                                <th className="px-3 py-2 font-medium">Paket</th>
                                <th className="px-3 py-2 font-medium">Harga / bulan</th>
                                <th className="px-3 py-2 font-medium">Outlet</th>
                                <th className="px-3 py-2 font-medium">User</th>
                                <th className="px-3 py-2 font-medium">Produk</th>
                                <th className="px-3 py-2 font-medium">Fitur</th>
                                <th className="px-3 py-2 font-medium">Status</th>
                                <th className="px-3 py-2" />
                            </tr>
                        </thead>
                        <tbody>
                            {plans.map((plan) => (
                                <tr key={plan.id} className="border-b border-zinc-100 last:border-0">
                                    <td className="px-3 py-2">
                                        <div className="font-medium">{plan.name}</div>
                                        <div className="text-xs text-zinc-500">{plan.slug}</div>
                                    </td>
                                    <td className="px-3 py-2 whitespace-nowrap">{rupiah.format(Number(plan.price))}</td>
                                    <td className="px-3 py-2">{limit(plan.max_outlets)}</td>
                                    <td className="px-3 py-2">{limit(plan.max_users)}</td>
                                    <td className="px-3 py-2">{limit(plan.max_products)}</td>
                                    <td className="px-3 py-2">{featureLabels(plan) || '-'}</td>
                                    <td className="px-3 py-2">{plan.is_active ? 'Aktif' : 'Diarsipkan'}</td>
                                    <td className="px-3 py-2 text-right">
                                        <Link
                                            href={`/platform/plans/${plan.id}/edit`}
                                            className="text-zinc-700 underline"
                                        >
                                            Ubah
                                        </Link>
                                    </td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            )}
        </PlatformLayout>
    );
}
