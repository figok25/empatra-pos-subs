import { Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';
import type { Outlet } from '../types/outlet';

interface Props {
    /** Present when editing. */
    outlet?: Outlet;
    submitLabel: string;
}

const inputClass = 'w-full rounded-md border border-zinc-300 px-3 py-2 text-sm';

export default function OutletForm({ outlet, submitLabel }: Props) {
    const form = useForm({
        code: outlet?.code ?? '',
        name: outlet?.name ?? '',
        address: outlet?.address ?? '',
        phone: outlet?.phone ?? '',
        manager_name: outlet?.manager_name ?? '',
    });

    function submit(event: FormEvent) {
        event.preventDefault();

        if (outlet) {
            form.put(`/admin/outlets/${outlet.id}`);
        } else {
            form.post('/admin/outlets');
        }
    }

    return (
        <form onSubmit={submit} noValidate className="mt-4 w-full max-w-md space-y-4 rounded-lg bg-white p-6 shadow-sm">
            <div className="space-y-1">
                <label htmlFor="code" className="text-sm font-medium">
                    Kode outlet
                </label>
                <input
                    id="code"
                    value={form.data.code}
                    onChange={(event) => form.setData('code', event.target.value.toUpperCase())}
                    autoComplete="off"
                    className={inputClass}
                />
                <p className="text-xs text-zinc-500">Huruf besar, angka, tanda hubung. Contoh: PUSAT atau CAB-01.</p>
                {form.errors.code && <p className="text-sm text-red-600">{form.errors.code}</p>}
            </div>

            <div className="space-y-1">
                <label htmlFor="name" className="text-sm font-medium">
                    Nama outlet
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
                <label htmlFor="address" className="text-sm font-medium">
                    Alamat
                </label>
                <textarea
                    id="address"
                    rows={3}
                    value={form.data.address}
                    onChange={(event) => form.setData('address', event.target.value)}
                    className={inputClass}
                />
                {form.errors.address && <p className="text-sm text-red-600">{form.errors.address}</p>}
            </div>

            <div className="space-y-1">
                <label htmlFor="phone" className="text-sm font-medium">
                    Telepon
                </label>
                <input
                    id="phone"
                    value={form.data.phone}
                    onChange={(event) => form.setData('phone', event.target.value)}
                    autoComplete="off"
                    className={inputClass}
                />
                {form.errors.phone && <p className="text-sm text-red-600">{form.errors.phone}</p>}
            </div>

            <div className="space-y-1">
                <label htmlFor="manager_name" className="text-sm font-medium">
                    Penanggung jawab
                </label>
                <input
                    id="manager_name"
                    value={form.data.manager_name}
                    onChange={(event) => form.setData('manager_name', event.target.value)}
                    autoComplete="off"
                    className={inputClass}
                />
                {form.errors.manager_name && <p className="text-sm text-red-600">{form.errors.manager_name}</p>}
            </div>

            <div className="flex items-center gap-3">
                <button
                    type="submit"
                    disabled={form.processing}
                    className="rounded-md bg-zinc-900 px-3 py-2 text-sm font-medium text-white disabled:opacity-50"
                >
                    {submitLabel}
                </button>
                <Link href="/admin/outlets" className="text-sm text-zinc-600">
                    Batal
                </Link>
            </div>
        </form>
    );
}
