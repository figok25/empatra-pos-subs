import { Link, router, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';
import PlatformLayout from '../../../layouts/PlatformLayout';
import { accessText, formatDate, invoiceStatusLabel, periodLabel, subscriptionStatusLabel } from '../../../lib/labels';
import { formatRupiah } from '../../../lib/money';
import type { Access } from '../../../types/access';
import type { Invoice } from '../../../types/invoice';
import type { Plan } from '../../../types/plan';
import type { Subscription } from '../../../types/subscription';

interface Props {
    name: string;
    status?: string | null;
    tenant: { id: number; name: string; slug: string; status: 'active' | 'suspended'; created_at: string };
    access: Access;
    subscriptions: Subscription[];
    invoices: Invoice[];
    plans: Plan[];
    canGrantTrial: boolean;
}

export default function Show({ name, status, tenant, access, subscriptions, invoices, plans, canGrantTrial }: Props) {
    const suspend = useForm({ reason: '' });
    const trial = useForm({
        plan_id: plans.length > 0 ? String(plans[Math.floor(plans.length / 2)].id) : '',
        days: '14',
    });

    function submitSuspend(event: FormEvent) {
        event.preventDefault();

        if (window.confirm(`Tangguhkan ${tenant.name}? Semua penggunanya langsung diblokir.`)) {
            suspend.post(`/platform/tenants/${tenant.id}/suspend`);
        }
    }

    function reactivate() {
        if (window.confirm(`Aktifkan kembali ${tenant.name}?`)) {
            router.post(`/platform/tenants/${tenant.id}/reactivate`);
        }
    }

    function submitTrial(event: FormEvent) {
        event.preventDefault();

        trial.transform((data) => ({
            plan_id: data.plan_id === '' ? null : Number(data.plan_id),
            days: data.days === '' ? null : Number(data.days),
        }));

        trial.post(`/platform/tenants/${tenant.id}/trial`);
    }

    const inputClass = 'w-full rounded-md border border-zinc-300 px-3 py-2 text-sm';

    return (
        <PlatformLayout name={name}>
            {status && (
                <p role="status" className="mb-4 rounded-md bg-green-50 px-3 py-2 text-sm text-green-800">
                    {status}
                </p>
            )}

            <Link href="/platform" className="text-sm text-zinc-600 underline">
                Semua tenant
            </Link>
            <h1 className="mt-2 text-lg font-semibold">{tenant.name}</h1>

            <dl className="mt-4 grid max-w-md grid-cols-2 gap-2 rounded-lg bg-white p-4 text-sm shadow-sm">
                <dt className="text-zinc-500">Kode</dt>
                <dd>{tenant.slug}</dd>
                <dt className="text-zinc-500">Status</dt>
                <dd>{tenant.status === 'active' ? 'Aktif' : 'Ditangguhkan'}</dd>
                <dt className="text-zinc-500">Langganan</dt>
                <dd>{accessText(access)}</dd>
                <dt className="text-zinc-500">Dibuat</dt>
                <dd>{formatDate(tenant.created_at)}</dd>
            </dl>

            <div className="mt-6 grid max-w-3xl gap-4 md:grid-cols-2">
                {tenant.status === 'active' ? (
                    <form onSubmit={submitSuspend} className="space-y-2 rounded-lg bg-white p-4 shadow-sm">
                        <h2 className="text-sm font-semibold">Tangguhkan tenant</h2>
                        <label htmlFor="reason" className="text-sm">
                            Alasan (tersimpan di audit, tidak ditampilkan ke tenant)
                        </label>
                        <textarea
                            id="reason"
                            rows={3}
                            value={suspend.data.reason}
                            onChange={(event) => suspend.setData('reason', event.target.value)}
                            className={inputClass}
                        />
                        {suspend.errors.reason && <p className="text-sm text-red-600">{suspend.errors.reason}</p>}
                        <button
                            type="submit"
                            disabled={suspend.processing || suspend.data.reason.trim() === ''}
                            className="rounded-md border border-red-300 px-3 py-2 text-sm font-medium text-red-700 disabled:opacity-50"
                        >
                            Tangguhkan
                        </button>
                    </form>
                ) : (
                    <div className="space-y-2 rounded-lg bg-white p-4 shadow-sm">
                        <h2 className="text-sm font-semibold">Tenant ditangguhkan</h2>
                        <p className="text-sm text-zinc-600">
                            Semua penggunanya diblokir sampai tenant diaktifkan kembali.
                        </p>
                        <button
                            type="button"
                            onClick={reactivate}
                            className="rounded-md bg-zinc-900 px-3 py-2 text-sm font-medium text-white"
                        >
                            Aktifkan kembali
                        </button>
                    </div>
                )}

                {canGrantTrial && (
                    <form onSubmit={submitTrial} className="space-y-2 rounded-lg bg-white p-4 shadow-sm">
                        <h2 className="text-sm font-semibold">Beri trial</h2>
                        <label htmlFor="plan_id" className="text-sm">
                            Paket
                        </label>
                        <select
                            id="plan_id"
                            value={trial.data.plan_id}
                            onChange={(event) => trial.setData('plan_id', event.target.value)}
                            className={inputClass}
                        >
                            {plans.map((plan) => (
                                <option key={plan.id} value={plan.id}>
                                    {plan.name}
                                </option>
                            ))}
                        </select>
                        {trial.errors.plan_id && <p className="text-sm text-red-600">{trial.errors.plan_id}</p>}
                        <label htmlFor="days" className="text-sm">
                            Lama (hari)
                        </label>
                        <input
                            id="days"
                            type="number"
                            min={1}
                            max={90}
                            value={trial.data.days}
                            onChange={(event) => trial.setData('days', event.target.value)}
                            className={inputClass}
                        />
                        {trial.errors.days && <p className="text-sm text-red-600">{trial.errors.days}</p>}
                        <button
                            type="submit"
                            disabled={trial.processing}
                            className="rounded-md bg-zinc-900 px-3 py-2 text-sm font-medium text-white disabled:opacity-50"
                        >
                            Mulai trial
                        </button>
                    </form>
                )}
            </div>

            <h2 className="mt-8 text-sm font-semibold">Riwayat langganan</h2>
            {subscriptions.length === 0 ? (
                <p className="mt-2 text-sm text-zinc-600">Belum pernah berlangganan.</p>
            ) : (
                <div className="mt-2 overflow-x-auto rounded-lg border border-zinc-200 bg-white">
                    <table className="w-full text-left text-sm">
                        <thead className="border-b border-zinc-200 text-zinc-500">
                            <tr>
                                <th className="px-3 py-2 font-medium">Paket</th>
                                <th className="px-3 py-2 font-medium">Status</th>
                                <th className="px-3 py-2 font-medium">Mulai</th>
                                <th className="px-3 py-2 font-medium">Berakhir</th>
                            </tr>
                        </thead>
                        <tbody>
                            {subscriptions.map((subscription) => (
                                <tr key={subscription.id} className="border-b border-zinc-100 last:border-0">
                                    <td className="px-3 py-2">{subscription.plan_name}</td>
                                    <td className="px-3 py-2">{subscriptionStatusLabel[subscription.status]}</td>
                                    <td className="px-3 py-2">{formatDate(subscription.starts_at)}</td>
                                    <td className="px-3 py-2">{formatDate(subscription.ends_at)}</td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            )}

            <h2 className="mt-8 text-sm font-semibold">Invoice</h2>
            {invoices.length === 0 ? (
                <p className="mt-2 text-sm text-zinc-600">Belum ada invoice.</p>
            ) : (
                <div className="mt-2 overflow-x-auto rounded-lg border border-zinc-200 bg-white">
                    <table className="w-full text-left text-sm">
                        <thead className="border-b border-zinc-200 text-zinc-500">
                            <tr>
                                <th className="px-3 py-2 font-medium">Nomor</th>
                                <th className="px-3 py-2 font-medium">Paket</th>
                                <th className="px-3 py-2 font-medium">Nominal</th>
                                <th className="px-3 py-2 font-medium">Status</th>
                            </tr>
                        </thead>
                        <tbody>
                            {invoices.map((invoice) => (
                                <tr key={invoice.id} className="border-b border-zinc-100 last:border-0">
                                    <td className="px-3 py-2 whitespace-nowrap">{invoice.number}</td>
                                    <td className="px-3 py-2">
                                        {invoice.plan_name}, {periodLabel[invoice.period]}
                                    </td>
                                    <td className="px-3 py-2 whitespace-nowrap">{formatRupiah(invoice.amount)}</td>
                                    <td className="px-3 py-2">{invoiceStatusLabel[invoice.status]}</td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            )}
        </PlatformLayout>
    );
}
