import { Link, useForm } from '@inertiajs/react';
import { useState } from 'react';
import type { FormEvent } from 'react';
import type { Cashier, OutletChoice } from '../types/cashier';

interface Props {
    /** Present when editing; a new cashier also asks for a first password. */
    cashier?: Cashier;
    /** The active outlets to choose from. */
    outlets: OutletChoice[];
    /** The active outlets the cashier works at now. */
    selected?: number[];
    submitLabel: string;
}

const inputClass = 'w-full rounded-md border border-zinc-300 px-3 py-2 text-sm';

export default function CashierForm({ cashier, outlets, selected = [], submitLabel }: Props) {
    const [showPassword, setShowPassword] = useState(false);
    const form = useForm({
        name: cashier?.name ?? '',
        email: cashier?.email ?? '',
        password: '',
        outlet_ids: selected,
    });

    function toggle(id: number) {
        form.setData(
            'outlet_ids',
            form.data.outlet_ids.includes(id)
                ? form.data.outlet_ids.filter((item) => item !== id)
                : [...form.data.outlet_ids, id],
        );
    }

    function submit(event: FormEvent) {
        event.preventDefault();

        if (cashier) {
            form.transform(({ name, email, outlet_ids }) => ({ name, email, outlet_ids }));
            form.put(`/admin/cashiers/${cashier.id}`);
        } else {
            form.transform((data) => data);
            form.post('/admin/cashiers');
        }
    }

    return (
        <form onSubmit={submit} noValidate className="mt-4 w-full max-w-md space-y-4 rounded-lg bg-white p-6 shadow-sm">
            <div className="space-y-1">
                <label htmlFor="name" className="text-sm font-medium">
                    Nama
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
                <label htmlFor="email" className="text-sm font-medium">
                    Email
                </label>
                <input
                    id="email"
                    type="email"
                    value={form.data.email}
                    onChange={(event) => form.setData('email', event.target.value)}
                    autoComplete="off"
                    className={inputClass}
                />
                <p className="text-xs text-zinc-500">Dipakai kasir untuk masuk. Satu email hanya untuk satu akun.</p>
                {form.errors.email && <p className="text-sm text-red-600">{form.errors.email}</p>}
            </div>

            {!cashier && (
                <div className="space-y-1">
                    <label htmlFor="password" className="text-sm font-medium">
                        Kata sandi
                    </label>
                    <div className="flex gap-2">
                        <input
                            id="password"
                            type={showPassword ? 'text' : 'password'}
                            value={form.data.password}
                            onChange={(event) => form.setData('password', event.target.value)}
                            autoComplete="new-password"
                            className={inputClass}
                        />
                        <button
                            type="button"
                            onClick={() => setShowPassword((shown) => !shown)}
                            className="rounded-md border border-zinc-300 px-3 py-2 text-sm whitespace-nowrap"
                        >
                            {showPassword ? 'Sembunyikan' : 'Lihat'}
                        </button>
                    </div>
                    <p className="text-xs text-zinc-500">Minimal 8 karakter. Sampaikan kepada kasir.</p>
                    {form.errors.password && <p className="text-sm text-red-600">{form.errors.password}</p>}
                </div>
            )}

            <fieldset className="space-y-2">
                <legend className="text-sm font-medium">Outlet</legend>
                {outlets.length === 0 ? (
                    <p className="text-sm text-zinc-600">
                        Belum ada outlet aktif.{' '}
                        <Link href="/admin/outlets/create" className="underline">
                            Tambah outlet
                        </Link>
                    </p>
                ) : (
                    outlets.map((outlet) => (
                        <label key={outlet.id} className="flex items-center gap-2 text-sm">
                            <input
                                type="checkbox"
                                checked={form.data.outlet_ids.includes(outlet.id)}
                                onChange={() => toggle(outlet.id)}
                            />
                            {outlet.name} ({outlet.code})
                        </label>
                    ))
                )}
                <p className="text-xs text-zinc-500">Kasir hanya bisa berjualan di outlet yang dicentang.</p>
                {form.errors.outlet_ids && <p className="text-sm text-red-600">{form.errors.outlet_ids}</p>}
            </fieldset>

            <div className="flex items-center gap-3">
                <button
                    type="submit"
                    disabled={form.processing}
                    className="rounded-md bg-zinc-900 px-3 py-2 text-sm font-medium text-white disabled:opacity-50"
                >
                    {submitLabel}
                </button>
                <Link href="/admin/cashiers" className="text-sm text-zinc-600">
                    Batal
                </Link>
            </div>
        </form>
    );
}
