import { Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';
import AdminLayout from '../../../layouts/AdminLayout';
import { periodLabel } from '../../../lib/labels';
import { formatRupiah } from '../../../lib/money';
import type { Access } from '../../../types/access';
import type { Plan } from '../../../types/plan';

type PlanOption = Pick<
    Plan,
    | 'id'
    | 'name'
    | 'price'
    | 'max_outlets'
    | 'max_users'
    | 'max_products'
    | 'has_members'
    | 'has_export'
    | 'has_accounting_reports'
> & { yearly_price: string };

interface Props {
    name: string;
    tenant: string;
    access: Access;
    plans: PlanOption[];
    hasBankAccount: boolean;
    unpaidInvoiceId: number | null;
}

const limit = (value: number | null) => (value === null ? 'tak terbatas' : value.toLocaleString('id-ID'));

function features(plan: PlanOption) {
    return [
        plan.has_members && 'member',
        plan.has_export && 'ekspor',
        plan.has_accounting_reports && 'laporan akuntansi',
    ]
        .filter(Boolean)
        .join(', ');
}

export default function Request({ name, tenant, access, plans, hasBankAccount, unpaidInvoiceId }: Props) {
    const form = useForm<{ plan_id: number | null; period: 'monthly' | 'yearly' }>({
        plan_id: null,
        period: 'monthly',
    });

    function submit(event: FormEvent) {
        event.preventDefault();
        form.post('/admin/billing/invoices');
    }

    return (
        <AdminLayout tenant={tenant} name={name} access={access}>
            <Link href="/admin/billing" className="text-sm text-zinc-600 underline">
                Semua tagihan
            </Link>
            <h1 className="mt-2 text-lg font-semibold">Perpanjang atau pilih paket</h1>

            {unpaidInvoiceId !== null ? (
                <p role="status" className="mt-4 max-w-md rounded-md bg-amber-50 px-3 py-2 text-sm text-amber-800">
                    Masih ada invoice yang belum dibayar.{' '}
                    <Link href={`/admin/billing/${unpaidInvoiceId}`} className="underline">
                        Bayar atau batalkan invoice itu
                    </Link>{' '}
                    sebelum meminta yang baru.
                </p>
            ) : !hasBankAccount ? (
                <p role="status" className="mt-4 max-w-md rounded-md bg-amber-50 px-3 py-2 text-sm text-amber-800">
                    Pembayaran belum bisa diproses. Hubungi Empatra.
                </p>
            ) : plans.length === 0 ? (
                <p className="mt-4 text-sm text-zinc-600">Belum ada paket yang tersedia.</p>
            ) : (
                <form onSubmit={submit} className="mt-4 w-full max-w-xl space-y-6">
                    <fieldset className="space-y-3">
                        <legend className="text-sm font-semibold">Paket</legend>
                        {plans.map((plan) => (
                            <label
                                key={plan.id}
                                className="flex cursor-pointer items-start gap-3 rounded-lg bg-white p-4 text-sm shadow-sm"
                            >
                                <input
                                    type="radio"
                                    name="plan_id"
                                    value={plan.id}
                                    checked={form.data.plan_id === plan.id}
                                    onChange={() => form.setData('plan_id', plan.id)}
                                    className="mt-1"
                                />
                                <span className="space-y-1">
                                    <span className="block font-semibold">
                                        {plan.name}, {formatRupiah(plan.price)} per bulan
                                    </span>
                                    <span className="block text-zinc-600">
                                        Outlet {limit(plan.max_outlets)}, user {limit(plan.max_users)}, produk{' '}
                                        {limit(plan.max_products)}
                                    </span>
                                    {features(plan) && (
                                        <span className="block text-zinc-600">Fitur: {features(plan)}</span>
                                    )}
                                </span>
                            </label>
                        ))}
                        {form.errors.plan_id && <p className="text-sm text-red-600">{form.errors.plan_id}</p>}
                    </fieldset>

                    <fieldset className="space-y-2">
                        <legend className="text-sm font-semibold">Periode</legend>
                        {(['monthly', 'yearly'] as const).map((period) => {
                            const plan = plans.find((candidate) => candidate.id === form.data.plan_id);
                            const amount = plan ? (period === 'monthly' ? plan.price : plan.yearly_price) : null;

                            return (
                                <label key={period} className="flex items-center gap-3 text-sm">
                                    <input
                                        type="radio"
                                        name="period"
                                        value={period}
                                        checked={form.data.period === period}
                                        onChange={() => form.setData('period', period)}
                                    />
                                    <span>
                                        {periodLabel[period]}
                                        {amount !== null && `: ${formatRupiah(amount)}`}
                                    </span>
                                </label>
                            );
                        })}
                        {form.errors.period && <p className="text-sm text-red-600">{form.errors.period}</p>}
                    </fieldset>

                    <button
                        type="submit"
                        disabled={form.processing || form.data.plan_id === null}
                        className="rounded-md bg-zinc-900 px-3 py-2 text-sm font-medium text-white disabled:opacity-50"
                    >
                        Buat invoice
                    </button>
                </form>
            )}
        </AdminLayout>
    );
}
