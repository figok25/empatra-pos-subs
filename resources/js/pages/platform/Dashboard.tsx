import { Link } from '@inertiajs/react';
import PlatformLayout from '../../layouts/PlatformLayout';
import type { Subscription } from '../../types/subscription';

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
    subscriptions: Subscription[];
}

const statusLabel = { active: 'Aktif', suspended: 'Ditangguhkan' };
const subscriptionLabel = { trialing: 'Trial', active: 'Berlangganan', expired: 'Berakhir', canceled: 'Dibatalkan' };

function subscriptionText(subscription: Subscription | undefined) {
    if (!subscription) {
        return 'Belum berlangganan';
    }

    const until = new Date(subscription.ends_at).toLocaleDateString('id-ID');

    return `${subscriptionLabel[subscription.status]} ${subscription.plan_name}, sampai ${until}`;
}

export default function Dashboard({ name, status, tenants, subscriptions }: Props) {
    return (
        <PlatformLayout name={name}>
            {status && (
                <p role="status" className="mb-4 rounded-md bg-green-50 px-3 py-2 text-sm text-green-800">
                    {status}
                </p>
            )}

            <div className="flex items-center justify-between gap-4">
                <h1 className="text-lg font-semibold">Tenant</h1>
                <Link
                    href="/platform/tenants/create"
                    className="rounded-md bg-zinc-900 px-3 py-2 text-sm font-medium text-white"
                >
                    Tambah tenant
                </Link>
            </div>

            {tenants.length === 0 ? (
                <p className="mt-4 text-sm text-zinc-600">Belum ada tenant. Tambahkan tenant pertama.</p>
            ) : (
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
                            {tenants.map((tenant) => (
                                <tr key={tenant.id} className="border-b border-zinc-100 last:border-0">
                                    <td className="px-3 py-2">{tenant.name}</td>
                                    <td className="px-3 py-2">{tenant.slug}</td>
                                    <td className="px-3 py-2">{statusLabel[tenant.status]}</td>
                                    <td className="px-3 py-2">
                                        {subscriptionText(subscriptions.find((item) => item.tenant_id === tenant.id))}
                                    </td>
                                    <td className="px-3 py-2">
                                        {new Date(tenant.created_at).toLocaleDateString('id-ID')}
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
