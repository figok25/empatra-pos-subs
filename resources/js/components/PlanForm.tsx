import { Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';
import type { Plan } from '../types/plan';

interface Props {
    /** Present when editing. The plan's code is shown but cannot be changed. */
    plan?: Plan;
    submitLabel: string;
}

const limits = [
    { name: 'max_outlets', label: 'Batas outlet' },
    { name: 'max_users', label: 'Batas user' },
    { name: 'max_products', label: 'Batas produk' },
] as const;

const features = [
    { name: 'has_members', label: 'Fitur member' },
    { name: 'has_export', label: 'Ekspor data' },
    { name: 'has_accounting_reports', label: 'Laporan akuntansi' },
] as const;

function limitText(value: number | null | undefined) {
    return value == null ? '' : String(value);
}

/** A blank number box means "not set": no limit for a limit, and a missing value for the price. */
function toNumber(value: string) {
    return value === '' ? null : Number(value);
}

export default function PlanForm({ plan, submitLabel }: Props) {
    const form = useForm({
        name: plan?.name ?? '',
        slug: plan?.slug ?? '',
        price: plan ? String(Number(plan.price)) : '',
        max_outlets: limitText(plan?.max_outlets),
        max_users: limitText(plan?.max_users),
        max_products: limitText(plan?.max_products),
        has_members: plan?.has_members ?? false,
        has_export: plan?.has_export ?? false,
        has_accounting_reports: plan?.has_accounting_reports ?? false,
        is_active: plan?.is_active ?? true,
    });

    function submit(event: FormEvent) {
        event.preventDefault();

        form.transform((data) => ({
            name: data.name,
            ...(plan ? {} : { slug: data.slug }),
            price: toNumber(data.price),
            max_outlets: toNumber(data.max_outlets),
            max_users: toNumber(data.max_users),
            max_products: toNumber(data.max_products),
            has_members: data.has_members,
            has_export: data.has_export,
            has_accounting_reports: data.has_accounting_reports,
            is_active: data.is_active,
        }));

        if (plan) {
            form.put(`/platform/plans/${plan.id}`);
        } else {
            form.post('/platform/plans');
        }
    }

    const inputClass = 'w-full rounded-md border border-zinc-300 px-3 py-2 text-sm disabled:bg-zinc-100';

    return (
        <form onSubmit={submit} className="mt-4 w-full max-w-md space-y-4 rounded-lg bg-white p-6 shadow-sm">
            <div className="space-y-1">
                <label htmlFor="name" className="text-sm font-medium">
                    Nama paket
                </label>
                <input
                    id="name"
                    value={form.data.name}
                    onChange={(event) => form.setData('name', event.target.value)}
                    autoComplete="off"
                    className={inputClass}
                />
                {form.errors.name && <p className="text-sm text-red-600">{form.errors.name}</p>}
            </div>

            <div className="space-y-1">
                <label htmlFor="slug" className="text-sm font-medium">
                    Kode paket
                </label>
                <input
                    id="slug"
                    value={form.data.slug}
                    onChange={(event) => form.setData('slug', event.target.value)}
                    disabled={plan !== undefined}
                    autoComplete="off"
                    className={inputClass}
                />
                <p className="text-xs text-zinc-500">
                    {plan
                        ? 'Kode tidak dapat diubah.'
                        : 'Huruf kecil, angka, dan tanda hubung. Tidak dapat diubah setelah dibuat.'}
                </p>
                {form.errors.slug && <p className="text-sm text-red-600">{form.errors.slug}</p>}
            </div>

            <div className="space-y-1">
                <label htmlFor="price" className="text-sm font-medium">
                    Harga per bulan (Rp)
                </label>
                <input
                    id="price"
                    type="number"
                    inputMode="numeric"
                    min={0}
                    step={1}
                    value={form.data.price}
                    onChange={(event) => form.setData('price', event.target.value)}
                    className={inputClass}
                />
                <p className="text-xs text-zinc-500">Rupiah penuh tanpa titik. Isi 0 untuk paket gratis.</p>
                {form.errors.price && <p className="text-sm text-red-600">{form.errors.price}</p>}
            </div>

            {limits.map((field) => (
                <div key={field.name} className="space-y-1">
                    <label htmlFor={field.name} className="text-sm font-medium">
                        {field.label}
                    </label>
                    <input
                        id={field.name}
                        type="number"
                        inputMode="numeric"
                        min={1}
                        step={1}
                        placeholder="Tak terbatas"
                        value={form.data[field.name]}
                        onChange={(event) => form.setData(field.name, event.target.value)}
                        className={inputClass}
                    />
                    {form.errors[field.name] && <p className="text-sm text-red-600">{form.errors[field.name]}</p>}
                </div>
            ))}

            <fieldset className="space-y-2">
                <legend className="text-sm font-medium">Fitur</legend>
                {features.map((field) => (
                    <label key={field.name} className="flex items-center gap-2 text-sm">
                        <input
                            type="checkbox"
                            checked={form.data[field.name]}
                            onChange={(event) => form.setData(field.name, event.target.checked)}
                        />
                        {field.label}
                    </label>
                ))}
            </fieldset>

            <div className="space-y-1">
                <label className="flex items-center gap-2 text-sm font-medium">
                    <input
                        type="checkbox"
                        checked={form.data.is_active}
                        onChange={(event) => form.setData('is_active', event.target.checked)}
                    />
                    Paket aktif
                </label>
                <p className="text-xs text-zinc-500">Paket yang tidak aktif tidak bisa dipilih untuk langganan baru.</p>
            </div>

            <div className="flex items-center gap-3">
                <button
                    type="submit"
                    disabled={form.processing}
                    className="rounded-md bg-zinc-900 px-3 py-2 text-sm font-medium text-white disabled:opacity-50"
                >
                    {submitLabel}
                </button>
                <Link href="/platform/plans" className="text-sm text-zinc-600">
                    Batal
                </Link>
            </div>
        </form>
    );
}
