import { Link } from '@inertiajs/react';
import PlatformLayout from '../../layouts/PlatformLayout';
import { accessText, formatDate } from '../../lib/labels';
import { formatRupiah } from '../../lib/money';
import type { Access } from '../../types/access';

interface Tenant {
    id: number;
    name: string;
    slug: string;
    status: 'active' | 'suspended';
    created_at: string;
}

interface Props {
    name: string;
    status?: string | null;
    tenants: Tenant[];
    access: { tenant_id: number; access: Access }[];
    waitingPayments: number;
    unpaidInvoices: number;
    mrr: string;
    endingSoon: { tenant_id: number; tenant_name: string; plan_name: string; trialing: boolean; ends_at: string }[];
    endingSoonDays: number;
}

const statusLabel = { active: 'Aktif', suspended: 'Ditangguhkan' };

export default function Dashboard({
    name,
    status,
    tenants,
    access,
    waitingPayments,
    unpaidInvoices,
    mrr,
    endingSoon,
    endingSoonDays,
}: Props) {
    const accessOf = (tenant: Tenant) => access.find((item) => item.tenant_id === tenant.id)?.access;
    const count = (state: Access['state'], trialing?: boolean) =>
        access.filter(
            (item) =>
                item.access.state === state &&
                (trialing === undefined || (item.access.state === 'active' && item.access.trialing === trialing)),
        ).length;

    const cards = [
        { label: 'Tenant', value: tenants.length },
        { label: 'Berlangganan', value: count('active', false) },
        { label: 'Trial', value: count('active', true) },
        { label: 'Masa tenggang', value: count('grace') },
        { label: 'Berakhir', value: count('lapsed') },
        { label: 'Ditangguhkan', value: count('suspended') },
    ];

    return (
        <PlatformLayout name={name}>
            {status && (
                <p role="status" className="mb-4 rounded-md bg-green-50 px-3 py-2 text-sm text-green-800">
                    {status}
                </p>
            )}

            <div className="grid grid-cols-2 gap-3 md:grid-cols-6">
                {cards.map((card) => (
                    <div key={card.label} className="rounded-lg border border-zinc-200 bg-white p-3">
                        <div className="text-xs text-zinc-500">{card.label}</div>
                        <div className="text-xl font-semibold">{card.value}</div>
                    </div>
                ))}
            </div>

            <div className="mt-3 rounded-lg border border-zinc-200 bg-white p-3">
                <div className="text-xs text-zinc-500">MRR (harga paket, langganan berbayar yang sedang berjalan)</div>
                <div className="text-xl font-semibold">{formatRupiah(mrr)}</div>
            </div>

            <div className="mt-3 flex flex-wrap gap-3 text-sm">
                <Link href="/platform/payments" className="rounded-md bg-amber-50 px-3 py-2 text-amber-800">
                    {waitingPayments} pembayaran menunggu verifikasi
                </Link>
                <Link href="/platform/invoices" className="rounded-md bg-zinc-100 px-3 py-2 text-zinc-700">
                    {unpaidInvoices} invoice belum dibayar
                </Link>
            </div>

            <h2 className="mt-6 text-sm font-semibold">Akan berakhir dalam {endingSoonDays} hari</h2>
            {endingSoon.length === 0 ? (
                <p className="mt-2 text-sm text-zinc-600">Tidak ada.</p>
            ) : (
                <ul className="mt-2 divide-y divide-zinc-100 rounded-lg border border-zinc-200 bg-white text-sm">
                    {endingSoon.map((item) => (
                        <li
                            key={item.tenant_id}
                            className="flex flex-wrap items-center justify-between gap-2 px-3 py-2"
                        >
                            <Link href={`/platform/tenants/${item.tenant_id}`} className="underline">
                                {item.tenant_name}
                            </Link>
                            <span className="text-zinc-600">
                                {item.trialing ? 'Trial' : 'Berlangganan'} {item.plan_name}, berakhir{' '}
                                {formatDate(item.ends_at)}
                            </span>
                        </li>
                    ))}
                </ul>
            )}

            <div className="mt-6 flex items-center justify-between gap-4">
                <h1 className="text-lg font-semibold">Tenant</h1>
                <Link
                    href="/platform/tenants/create"
                    className="rounded-md bg-zinc-900 px-3 py-2 text-sm font-medium text-white"
                >
                    Tambah tenant
                </Link>
            </div>

            <div className="mt-4 overflow-x-auto rounded-lg border border-zinc-200 bg-white">
                <table className="w-full text-left text-sm">
                    <thead className="border-b border-zinc-200 text-zinc-500">
                        <tr>
                            <th className="px-3 py-2 font-medium">Nama</th>
                            <th className="px-3 py-2 font-medium">Kode</th>
                            <th className="px-3 py-2 font-medium">Status</th>
                            <th className="px-3 py-2 font-medium">Langganan</th>
                            <th className="px-3 py-2 font-medium">Dibuat</th>
                        </tr>
                    </thead>
                    <tbody>
                        {tenants.map((tenant) => {
                            const tenantAccess = accessOf(tenant);

                            return (
                                <tr key={tenant.id} className="border-b border-zinc-100 last:border-0">
                                    <td className="px-3 py-2">
                                        <Link href={`/platform/tenants/${tenant.id}`} className="underline">
                                            {tenant.name}
                                        </Link>
                                    </td>
                                    <td className="px-3 py-2">{tenant.slug}</td>
                                    <td className="px-3 py-2">{statusLabel[tenant.status]}</td>
                                    <td className="px-3 py-2">{tenantAccess ? accessText(tenantAccess) : '-'}</td>
                                    <td className="px-3 py-2">
                                        {new Date(tenant.created_at).toLocaleDateString('id-ID')}
                                    </td>
                                </tr>
                            );
                        })}
                    </tbody>
                </table>
            </div>
        </PlatformLayout>
    );
}
