import { Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';
import { formatRupiah } from '../../../lib/money';
import PlatformLayout from '../../../layouts/PlatformLayout';
import type { Plan } from '../../../types/plan';

interface Props {
    name: string;
    tenants: { id: number; name: string }[];
    plans: Plan[];
    hasBankAccount: boolean;
}

const YEARLY_MONTHS_CHARGED = 10;

export default function Create({ name, tenants, plans, hasBankAccount }: Props) {
    const form = useForm({
        tenant_id: tenants.length > 0 ? String(tenants[0].id) : '',
        plan_id: plans.length > 0 ? String(plans[0].id) : '',
        period: 'monthly',
    });

    const plan = plans.find((item) => String(item.id) === form.data.plan_id);
    const amount = plan ? Number(plan.price) * (form.data.period === 'yearly' ? YEARLY_MONTHS_CHARGED : 1) : null;

    function submit(event: FormEvent) {
        event.preventDefault();

        form.transform((data) => ({
            ...data,
            tenant_id: data.tenant_id === '' ? null : Number(data.tenant_id),
            plan_id: data.plan_id === '' ? null : Number(data.plan_id),
        }));

        form.post('/platform/invoices');
    }

    const inputClass = 'w-full rounded-md border border-zinc-300 px-3 py-2 text-sm';

    return (
        <PlatformLayout name={name}>
            <h1 className="text-lg font-semibold">Buat invoice</h1>

            {!hasBankAccount && (
                <p role="alert" className="mt-4 max-w-md rounded-md bg-amber-50 px-3 py-2 text-sm text-amber-800">
                    Rekening tujuan transfer belum diisi.{' '}
                    <Link href="/platform/settings" className="underline">
                        Isi di pengaturan
                    </Link>{' '}
                    sebelum membuat invoice.
                </p>
            )}

            <form onSubmit={submit} className="mt-4 w-full max-w-md space-y-4 rounded-lg bg-white p-6 shadow-sm">
                <div className="space-y-1">
                    <label htmlFor="tenant_id" className="text-sm font-medium">
                        Tenant
                    </label>
                    <select
                        id="tenant_id"
                        value={form.data.tenant_id}
                        onChange={(event) => form.setData('tenant_id', event.target.value)}
                        className={inputClass}
                    >
                        {tenants.map((tenant) => (
                            <option key={tenant.id} value={tenant.id}>
                                {tenant.name}
                            </option>
                        ))}
                    </select>
                    {form.errors.tenant_id && <p className="text-sm text-red-600">{form.errors.tenant_id}</p>}
                </div>

                <div className="space-y-1">
                    <label htmlFor="plan_id" className="text-sm font-medium">
                        Paket
                    </label>
                    <select
                        id="plan_id"
                        value={form.data.plan_id}
                        onChange={(event) => form.setData('plan_id', event.target.value)}
                        className={inputClass}
                    >
                        {plans.map((item) => (
                            <option key={item.id} value={item.id}>
                                {item.name}
                            </option>
                        ))}
                    </select>
                    {form.errors.plan_id && <p className="text-sm text-red-600">{form.errors.plan_id}</p>}
                </div>

                <div className="space-y-1">
                    <label htmlFor="period" className="text-sm font-medium">
                        Periode
                    </label>
                    <select
                        id="period"
                        value={form.data.period}
                        onChange={(event) => form.setData('period', event.target.value)}
                        className={inputClass}
                    >
                        <option value="monthly">Bulanan</option>
                        <option value="yearly">Tahunan (bayar 10 bulan untuk 12 bulan)</option>
                    </select>
                    {form.errors.period && <p className="text-sm text-red-600">{form.errors.period}</p>}
                </div>

                {amount !== null && (
                    <p className="text-sm">
                        Nominal: <span className="font-semibold">{formatRupiah(String(amount))}</span>
                    </p>
                )}

                <div className="flex items-center gap-3">
                    <button
                        type="submit"
                        disabled={form.processing || !hasBankAccount}
                        className="rounded-md bg-zinc-900 px-3 py-2 text-sm font-medium text-white disabled:opacity-50"
                    >
                        Terbitkan invoice
                    </button>
                    <Link href="/platform/invoices" className="text-sm text-zinc-600">
                        Batal
                    </Link>
                </div>
            </form>
        </PlatformLayout>
    );
}
