import { Link, useForm } from '@inertiajs/react';
import { useState } from 'react';
import type { FormEvent } from 'react';
import AdminLayout from '../../../layouts/AdminLayout';
import type { Access } from '../../../types/access';
import type { Cashier } from '../../../types/cashier';

interface Props {
    name: string;
    tenant: string;
    access: Access;
    cashier: Cashier;
}

export default function Password({ name, tenant, access, cashier }: Props) {
    const [show, setShow] = useState(false);
    const form = useForm({ password: '' });

    function submit(event: FormEvent) {
        event.preventDefault();

        form.put(`/admin/cashiers/${cashier.id}/password`);
    }

    return (
        <AdminLayout tenant={tenant} name={name} access={access}>
            <h1 className="text-lg font-semibold">Ganti kata sandi {cashier.name}</h1>
            <p className="mt-1 text-sm text-zinc-600">
                Kasir yang sedang masuk akan keluar dan perlu masuk lagi dengan kata sandi baru.
            </p>

            <form
                onSubmit={submit}
                noValidate
                className="mt-4 w-full max-w-md space-y-4 rounded-lg bg-white p-6 shadow-sm"
            >
                <div className="space-y-1">
                    <label htmlFor="password" className="text-sm font-medium">
                        Kata sandi baru
                    </label>
                    <div className="flex gap-2">
                        <input
                            id="password"
                            type={show ? 'text' : 'password'}
                            value={form.data.password}
                            onChange={(event) => form.setData('password', event.target.value)}
                            autoComplete="new-password"
                            className="w-full rounded-md border border-zinc-300 px-3 py-2 text-sm"
                        />
                        <button
                            type="button"
                            onClick={() => setShow((shown) => !shown)}
                            className="rounded-md border border-zinc-300 px-3 py-2 text-sm whitespace-nowrap"
                        >
                            {show ? 'Sembunyikan' : 'Lihat'}
                        </button>
                    </div>
                    <p className="text-xs text-zinc-500">Minimal 8 karakter.</p>
                    {form.errors.password && <p className="text-sm text-red-600">{form.errors.password}</p>}
                </div>

                <div className="flex items-center gap-3">
                    <button
                        type="submit"
                        disabled={form.processing}
                        className="rounded-md bg-zinc-900 px-3 py-2 text-sm font-medium text-white disabled:opacity-50"
                    >
                        Simpan kata sandi
                    </button>
                    <Link href="/admin/cashiers" className="text-sm text-zinc-600">
                        Batal
                    </Link>
                </div>
            </form>
        </AdminLayout>
    );
}
