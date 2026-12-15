import { Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';
import PlatformLayout from '../../../layouts/PlatformLayout';
import type { Plan } from '../../../types/plan';

interface Props {
    name: string;
    plans: Plan[];
}

const fields = [
    { name: 'name', label: 'Nama usaha', type: 'text', autoComplete: 'off' },
    {
        name: 'slug',
        label: 'Kode tenant',
        type: 'text',
        autoComplete: 'off',
        hint: 'Huruf kecil, angka, dan tanda hubung. Contoh: toko-maju',
    },
    { name: 'admin_name', label: 'Nama admin', type: 'text', autoComplete: 'off' },
    { name: 'admin_email', label: 'Email admin', type: 'email', autoComplete: 'off' },
    { name: 'admin_password', label: 'Password admin', type: 'password', autoComplete: 'new-password' },
    {
        name: 'admin_password_confirmation',
        label: 'Ulangi password admin',
        type: 'password',
        autoComplete: 'new-password',
    },
] as const;

export default function Create({ name, plans }: Props) {
    const form = useForm({
        name: '',
        slug: '',
        admin_name: '',
        admin_email: '',
        admin_password: '',
        admin_password_confirmation: '',
        owner_phone: '',
        start_trial: true,
        trial_plan_id: plans.length > 0 ? String(plans[Math.floor(plans.length / 2)].id) : '',
        trial_days: '14',
    });

    function submit(event: FormEvent) {
        event.preventDefault();

        form.transform((data) => ({
            ...data,
            trial_plan_id: data.trial_plan_id === '' ? null : Number(data.trial_plan_id),
            trial_days: data.trial_days === '' ? null : Number(data.trial_days),
        }));

        form.post('/platform/tenants');
    }

    const inputClass = 'w-full rounded-md border border-zinc-300 px-3 py-2 text-sm disabled:bg-zinc-100';

    return (
        <PlatformLayout name={name}>
            <h1 className="text-lg font-semibold">Tambah tenant</h1>

            <form
                onSubmit={submit}
                noValidate
                className="mt-4 w-full max-w-md space-y-4 rounded-lg bg-white p-6 shadow-sm"
            >
                {fields.map((field) => (
                    <div key={field.name} className="space-y-1">
                        <label htmlFor={field.name} className="text-sm font-medium">
                            {field.label}
                        </label>
                        <input
                            id={field.name}
                            type={field.type}
                            autoComplete={field.autoComplete}
                            value={form.data[field.name]}
                            onChange={(event) => form.setData(field.name, event.target.value)}
                            required
                            className={inputClass}
                        />
                        {'hint' in field && <p className="text-xs text-zinc-500">{field.hint}</p>}
                        {form.errors[field.name] && <p className="text-sm text-red-600">{form.errors[field.name]}</p>}
                    </div>
                ))}

                <div className="space-y-1">
                    <label htmlFor="owner_phone" className="text-sm font-medium">
                        Telepon pemilik (opsional)
                    </label>
                    <input
                        id="owner_phone"
                        type="tel"
                        autoComplete="off"
                        value={form.data.owner_phone}
                        onChange={(event) => form.setData('owner_phone', event.target.value)}
                        className={inputClass}
                    />
                    {form.errors.owner_phone && <p className="text-sm text-red-600">{form.errors.owner_phone}</p>}
                </div>

                <fieldset className="space-y-3 border-t border-zinc-200 pt-4">
                    <label className="flex items-center gap-2 text-sm font-medium">
                        <input
                            type="checkbox"
                            checked={form.data.start_trial}
                            onChange={(event) => form.setData('start_trial', event.target.checked)}
                        />
                        Mulai masa trial
                    </label>

                    <div className="space-y-1">
                        <label htmlFor="trial_plan_id" className="text-sm font-medium">
                            Paket trial
                        </label>
                        <select
                            id="trial_plan_id"
                            value={form.data.trial_plan_id}
                            onChange={(event) => form.setData('trial_plan_id', event.target.value)}
                            disabled={!form.data.start_trial}
                            className={inputClass}
                        >
                            {plans.map((plan) => (
                                <option key={plan.id} value={plan.id}>
                                    {plan.name}
                                </option>
                            ))}
                        </select>
                        {form.errors.trial_plan_id && (
                            <p className="text-sm text-red-600">{form.errors.trial_plan_id}</p>
                        )}
                    </div>

                    <div className="space-y-1">
                        <label htmlFor="trial_days" className="text-sm font-medium">
                            Lama trial (hari)
                        </label>
                        <input
                            id="trial_days"
                            type="number"
                            inputMode="numeric"
                            min={1}
                            max={90}
                            step={1}
                            value={form.data.trial_days}
                            onChange={(event) => form.setData('trial_days', event.target.value)}
                            disabled={!form.data.start_trial}
                            className={inputClass}
                        />
                        {form.errors.trial_days && <p className="text-sm text-red-600">{form.errors.trial_days}</p>}
                    </div>
                </fieldset>

                <div className="flex items-center gap-3">
                    <button
                        type="submit"
                        disabled={form.processing}
                        className="rounded-md bg-zinc-900 px-3 py-2 text-sm font-medium text-white disabled:opacity-50"
                    >
                        Simpan tenant
                    </button>
                    <Link href="/platform" className="text-sm text-zinc-600">
                        Batal
                    </Link>
                </div>
            </form>
        </PlatformLayout>
    );
}
